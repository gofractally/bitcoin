#[derive(psio::JsonText)]
struct ErrorBody {
    error: String,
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
                return reply(200, row);
            }
            if path == "/outpoint" {
                let Some(txid) = parameter(query, "txid") else {
                    return bad_request("Missing txid");
                };
                let Some(vout) = parameter(query, "vout").and_then(|v| v.parse::<u32>().ok())
                else {
                    return bad_request("Invalid vout");
                };
                if txid.len() != 64 || !txid.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return bad_request("Invalid txid");
                }
                return reply(
                    200,
                    UtxoTable::read().get_index_pk().get(&format!(
                        "{}:{:08x}",
                        txid.to_lowercase(),
                        vout
                    )),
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
