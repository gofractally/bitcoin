#[derive(psio::JsonText)]
struct ErrorBody {
    error: String,
}
// HTTP /header predates the binary relay. Preserve both displayed hashes,
// including the parent now stored only in the header itself. PSIO's default
// byte-array JSON is uppercase and would also expose the wire-order ID.
#[derive(psio::JsonText)]
struct HeaderReply {
    id: btcbridge_core::Hash32,
    parent: btcbridge_core::Hash32,
    height: u32,
    raw: String,
    chainwork: String,
    times: Vec<u32>,
    epoch_start: u32,
}

impl From<btcrelay::HeaderRow> for HeaderReply {
    fn from(row: btcrelay::HeaderRow) -> Self {
        use btcbridge_core::{hex, Hash32};
        Self {
            id: Hash32::internal(row.id),
            parent: Hash32::internal(row.raw[4..36].try_into().unwrap()),
            height: row.height,
            raw: hex::encode(row.raw),
            chainwork: hex::encode(row.chainwork),
            times: row.times,
            epoch_start: row.epoch_start,
        }
    }
}

#[cfg(test)]
#[test]
fn header_http_response_keeps_both_block_ids_in_bitcoin_display_order() {
    let mut raw = [0; 80];
    raw[4] = 0xab;
    raw[35] = 0xcd;
    let mut id = [0; 32];
    id[31] = 0xef;
    let reply = HeaderReply::from(btcrelay::HeaderRow {
        id,
        height: 42,
        raw,
        chainwork: [0xbc; 32],
        times: vec![123],
        epoch_start: 100,
    });
    let json = psio::to_json(&reply);
    assert!(json.contains(&format!(r#""id":"ef{}""#, "00".repeat(31))));
    assert!(json.contains(&format!(r#""parent":"cd{}ab""#, "00".repeat(30))));
    assert!(json.contains(&format!(r#""raw":"{}""#, btcbridge_core::hex::encode(raw))));
    assert!(json.contains(&format!(r#""chainwork":"{}""#, "bc".repeat(32))));
}

mod explorer;
mod graphql;
#[psibase::service(name = "btc+1", query = "Query")]
#[allow(non_snake_case)]
pub mod service {
    use crate::graphql::Query;
    use btcbridge::{AddressTable, UtxoTable};
    use psibase::*;
    #[derive(psio::JsonText)]
    struct Addresses {
        addresses: Vec<btcbridge::DepositAddress>,
        next: Option<u32>,
    }
    fn bad_request(error: &str) -> Option<HttpReply> {
        reply(
            400,
            crate::ErrorBody {
                error: error.into(),
            },
        )
    }
    // Another service's rows are not this one's to open: the relay and the
    // signing service are ASKED (their find* actions), and so is the ledger.
    fn parameter<'a>(query: &'a str, key: &str) -> Option<&'a str> {
        query.split('&').find_map(|p| {
            let (k, v) = p.split_once('=')?;
            (k == key).then_some(v)
        })
    }
    fn reply(status: u16, body: impl psio::json::JsonText) -> Option<HttpReply> {
        Some(HttpReply {
            status,
            contentType: "application/json".into(),
            body: psio::to_json(&body).into_bytes().into(),
            headers: vec![HttpHeader {
                name: "Cache-Control".into(),
                value: "no-store".into(),
            }],
        })
    }
    #[action]
    #[allow(unused_variables)]
    fn serveSys(
        request: HttpRequest,
        socket: Option<i32>,
        user: Option<AccountNumber>,
    ) -> Option<HttpReply> {
        assert_eq!(
            get_sender(),
            psibase::services::http_server::SERVICE,
            "Native HTTP server required"
        );
        // A plugin reads these from the supervisor's origin, with the user's session; without
        // these headers the browser withholds the reply from it.
        let mut cors = psibase::allow_cors_for_subdomains(&request, true);
        if !cors.is_empty() {
            cors.push(HttpHeader {
                name: "Access-Control-Allow-Credentials".into(),
                value: "true".into(),
            });
            // `Vary: Origin` is added by the node for a sibling origin; a second one is not needed.
        }
        // What the app's own page shows (graphql.rs), served as pql and
        // nothing else: asked by the app's client plugin as the signed-in
        // account. `user` is the visitor of the host the request was sent
        // to: a request passed on from another app's page carries that
        // app's visitor, and is answered as nobody.
        let passed_on = request
            .headers
            .iter()
            .any(|header| header.matches("X-Psibase-Via"));
        let asking = if passed_on { None } else { user };
        // (Its replies say their own headers: any origin may read them,
        // and what is one account's is answered by who asks, above.)
        if let Some(reply) = serve_pql(&request, &Query { user: asking }) {
            return Some(reply);
        }
        let mut reply = answer(&request)?;
        reply.headers.extend(cors);
        Some(reply)
    }
    fn answer(request: &HttpRequest) -> Option<HttpReply> {
        let target = request.target.to_string_lossy();
        let (path, query) = target.split_once('?').unwrap_or((&target, ""));
        if request.method == "GET" {
            if let Some(reply) = crate::explorer::serve(path, query) {
                return Some(reply);
            }
            if path == "/header" {
                let height = parameter(query, "height").and_then(|v| v.parse::<u32>().ok());
                let row = height.and_then(|h| btcrelay::Wrapper::call().findAt(h));
                return reply(200, row.map(crate::HeaderReply::from));
            }
            if path == "/outpoint" {
                let Some(txid) = parameter(query, "txid") else {
                    return bad_request("Missing txid");
                };
                let Some(vout) = parameter(query, "vout").and_then(|v| v.parse::<u32>().ok())
                else {
                    return bad_request("Invalid vout");
                };
                use psio::json::TextForm;
                let Some(txid) = btcbridge_core::Hash32::from_text(txid) else {
                    return bad_request("Invalid txid");
                };
                return reply(
                    200,
                    UtxoTable::read()
                        .get_index_pk()
                        .get(&btcbridge_core::OutputId { txid, vout }),
                );
            }
            if path == "/addresses" {
                let after = parameter(query, "after").unwrap_or("0").parse::<u32>();
                let limit = parameter(query, "limit").unwrap_or("200").parse::<usize>();
                let (Ok(after), Ok(limit)) = (after, limit) else {
                    return bad_request("Invalid cursor");
                };
                if !(1..=200).contains(&limit) {
                    return bad_request("Page size limit");
                }
                let mut rows: Vec<_> = AddressTable::read()
                    .get_index_pk()
                    .range(after..)
                    .take(limit + 1)
                    .collect();
                let next = rows.get(limit).map(|r| r.index);
                rows.truncate(limit);
                return reply(
                    200,
                    Addresses {
                        addresses: rows,
                        next,
                    },
                );
            }
        }
        serve_action_templates::<btcbridge::Wrapper>(&request)
            .or_else(|| serve_pack_action::<btcbridge::Wrapper>(&request))
            // Last, the app's folder: its listing and schemas are served
            // from there (and its pages, when it has some again).
            .or_else(|| serve_site(&request, "site"))
    }
}
