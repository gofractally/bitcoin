//! Bounded public explorer queries. Cursors are exclusive for descending history.
//!
//! Every answer is read from the bridge's tables, as they are at the block asked. A credited
//! deposit's receipt, a finished request and a settled batch are HISTORY: the service keeps each
//! 548 days (`btcbridge::HISTORY_SECONDS`) and then removes it (its clean-up). A row that was
//! cleaned up is simply not there: not in a list, and `null` or "Unknown" where it is asked for.
//! A batch is several rows, removed a step at a time with its own row last: while its own row is
//! there it is answered as BEING CLEANED UP ([`being_cleaned`]).
use btcbridge::*;
use btcbridge_core::{Hash32, OutputId, ScriptBytes};
use psibase::*;
use psio::json::TextForm;
use psio::{json::JsonText, to_json};
use std::collections::BTreeMap;
fn decode(value: &str) -> Result<String, String> {
    let bytes = value.as_bytes();
    let mut out = vec![];
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                if i + 2 >= bytes.len() {
                    return Err("Invalid query encoding".into());
                }
                let hi = (bytes[i + 1] as char)
                    .to_digit(16)
                    .ok_or("Invalid query encoding")?;
                let lo = (bytes[i + 2] as char)
                    .to_digit(16)
                    .ok_or("Invalid query encoding")?;
                out.push((hi * 16 + lo) as u8);
                i += 3;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8(out).map_err(|_| "Invalid query encoding".into())
}
fn parameters(query: &str) -> Result<BTreeMap<String, String>, String> {
    let mut result = BTreeMap::new();
    for part in query.split('&').filter(|s| !s.is_empty()) {
        let (key, value) = part.split_once('=').ok_or("Invalid query parameter")?;
        if result.insert(decode(key)?, decode(value)?).is_some() {
            return Err("Duplicate query parameter".into());
        }
    }
    Ok(result)
}
fn key_cursor(value: &str) -> Result<OutputId, String> {
    let (txid, vout) = value.split_once('-').ok_or("Invalid cursor")?;
    if vout.len() != 8 || !vout.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Invalid cursor".into());
    }
    Ok(OutputId {
        txid: Hash32::from_text(txid).ok_or("Invalid cursor")?,
        vout: u32::from_str_radix(vout, 16).map_err(|_| "Invalid cursor")?,
    })
}
fn height_cursor(value: &str) -> Result<(u32, OutputId), String> {
    let (height, key) = value.split_once('-').ok_or("Invalid cursor")?;
    Ok((
        height.parse().map_err(|_| "Invalid cursor")?,
        key_cursor(key)?,
    ))
}
fn cursor(height: u32, id: &OutputId) -> String {
    format!("{height}-{}-{:08x}", id.txid, id.vout)
}
// Public explorer HTTP is the sole text boundary. Build typed answers from
// the stored rows, then encode each answer once, just before sending it.
#[derive(psio::JsonText)]
struct Page<T: JsonText> {
    rows: Vec<T>,
    next: Option<String>,
}

#[derive(psio::JsonText)]
struct OutputRow {
    utxo: Utxo,
    address: Option<DepositAddress>,
}

#[derive(psio::JsonText)]
struct WithdrawalRow {
    withdrawal: Withdrawal,
    batch: Option<BatchSummary>,
}

fn page<T: JsonText>(mut rows: Vec<T>, limit: usize, next: impl FnOnce(&T) -> String) -> String {
    let more = rows.len() > limit;
    rows.truncate(limit);
    let next = if more { rows.last().map(next) } else { None };
    to_json(&Page { rows, next })
}
/// The cursor of a page of `/explorer/retired`: `<finished>-<number>`, when the last request
/// of the page before finished (seconds since 1970) and its number. A time of 0 is an open
/// request's, and no cursor of this list.
fn finished_cursor(value: &str) -> Result<(u64, u64), String> {
    let (finished, id) = value.split_once('-').ok_or("Invalid cursor")?;
    let finished: u64 = finished.parse().map_err(|_| "Invalid cursor")?;
    if finished == 0 {
        return Err("Invalid cursor".into());
    }
    Ok((finished, id.parse().map_err(|_| "Invalid cursor")?))
}
/// A finished request as `/explorer/retired` lists it: its row, with `status` as THE STATE IT
/// FINISHED FROM (a cancelled one's `cancelled_from`: 0, 4 or 5; a paid one's 1, in a batch, the
/// one state a request is paid from; the row's own `status` is 3 or 2), why (`reason`:
/// "cancelled" or "paid") and when (`retired`, the row's `finished`). The row's other members
/// are there as they are: `finished`, `cancelled_from`, and of a paid one `txid` and `paid_fee`.
#[derive(psio::JsonText)]
struct RetiredRequest {
    id: u64,
    owner: AccountNumber,
    address: String,
    script: ScriptBytes,
    amount: u64,
    max_fee: u64,
    service_fee: u64,
    created: u64,
    status: Option<u8>,
    batch: u32,
    paid_fee: u64,
    txid: btcbridge_core::PaymentId,
    finished: u64,
    cancelled_from: Option<u8>,
    reason: String,
    retired: u64,
}
fn retired_request(r: Withdrawal) -> RetiredRequest {
    let paid = r.status == ui::status::PAID;
    RetiredRequest {
        id: r.id,
        owner: r.owner,
        address: r.address,
        script: r.script,
        amount: r.amount,
        max_fee: r.max_fee,
        service_fee: r.service_fee,
        created: r.created,
        status: if paid {
            Some(ui::status::IN_BATCH)
        } else {
            r.cancelled_from
        },
        batch: r.batch,
        paid_fee: r.paid_fee,
        txid: r.txid,
        finished: r.finished,
        cancelled_from: r.cancelled_from,
        reason: if paid { "paid" } else { "cancelled" }.into(),
        retired: r.finished,
    }
}
#[derive(psio::JsonText)]
struct RevisionSummary {
    published_signers: Vec<u8>,
    batch: u32,
    revision: u32,
    txid: Hash32,
    fee: u64,
    change: u64,
    input_count: u32,
    output_count: u32,
    fee_rate: u64,
    gathered: Vec<u8>,
    ready: bool,
    created: u64,
    authorized_block: u32,
}
fn revision_summary(r: &Revision) -> RevisionSummary {
    let plan = &r.plan;
    let gathered: Vec<_> = (0..3u8)
        .filter(|s| {
            SignatureTable::read()
                .get_index_pk()
                .get(&(r.batch, r.revision, *s))
                .is_some()
        })
        .collect();
    let mut published = [0usize; 3];
    for link in SigningLinkTable::read()
        .get_index_pk()
        .range((r.batch, r.revision, 0, 0)..=(r.batch, r.revision, 2, u32::MAX))
    {
        if signing::Wrapper::call()
            .findRequest(link.request)
            .is_some_and(|h| !h.signature.is_empty())
        {
            published[link.signer as usize] += 1;
        }
    }
    let published_signers: Vec<_> = (0..3u8)
        .filter(|i| published[*i as usize] == plan.inputs.len() && !plan.inputs.is_empty())
        .collect();
    RevisionSummary {
        published_signers,
        batch: r.batch,
        revision: r.revision,
        txid: plan.txid,
        fee: plan.fee,
        change: plan.change,
        input_count: plan.inputs.len() as u32,
        output_count: (plan.payments.len() + 1) as u32,
        fee_rate: r.policy.fee_rate,
        gathered,
        ready: !r.raw.is_empty(),
        created: r.created,
        authorized_block: r.authorized_block,
    }
}
fn displayed_revision(batch: &Batch) -> u32 {
    if batch.status == 1 {
        TxTable::read()
            .get_index_pk()
            .get(&batch.txid.paid.expect("Settled batch has no transaction"))
            .map(|r| r.revision)
            .unwrap_or(batch.current_revision)
    } else {
        batch.current_revision
    }
}
/// The first second that is not expired at the block asked: the service's own figure
/// (`first_kept`) of that block's time, as its clean-up takes it.
fn kept_from() -> u64 {
    first_kept(now())
}
/// WHETHER A BATCH IS BEING CLEANED UP: it is settled, and was settled before `kept_from`, the
/// first second that is not expired. It is the clean-up's own comparison (`prune_batches`: a
/// time settled from 1 up to that second, and not that second; an outstanding batch's is 0).
/// NOTHING RECORDS THAT A BATCH'S CLEAN-UP BEGAN: from the second it expires any action may
/// remove its signing links, its signatures and its revisions, its own row last, and what is
/// left of them says nothing true of how it was signed. So from that second, whether or not a
/// row of it has gone, it is answered as ITS OWN ROW AND `cleaning: true` ([`cleaned`]), and no
/// figure read from the others. A batch that is not expired has every row it ever had.
fn being_cleaned(b: &Batch, kept_from: u64) -> bool {
    b.settled != 0 && b.settled < kept_from
}
/// What a read fails with, in words, if a batch that is not being cleaned up has no row for the
/// revision it shows. That cannot be: only the clean-up removes a revision, and only of a batch
/// that is expired at its own block's time, which is never after the time a read is answered at.
/// The words are for the day that is broken: the read then fails saying so, not with a bare trap.
const NO_REVISION: &str = "A batch that is not being cleaned up has no row for its revision";
/// A batch that is being cleaned up, as the detail and the lists answer it.
#[derive(psio::JsonText)]
struct Cleaning {
    batch: Batch,
    cleaning: bool,
}
#[derive(psio::JsonText)]
struct RevisionItem {
    revision: u32,
    txid: Hash32,
    ready: bool,
}
#[derive(psio::JsonText)]
struct ActiveBatch {
    batch: Batch,
    transaction: RevisionSummary,
    revisions: Vec<RevisionItem>,
}
// The public API has two object shapes. A batch being cleaned must omit
// transaction and revisions entirely, since those rows may already be gone.
enum BatchSummary {
    Clean(Cleaning),
    Active(ActiveBatch),
}
impl JsonText for BatchSummary {
    fn write_json(&self, w: &mut psio::json::Writer) -> Result<(), psio::json::JsonTextError> {
        match self {
            Self::Clean(c) => c.write_json(w),
            Self::Active(b) => b.write_json(w),
        }
    }
    fn read_json(r: &mut psio::json::Reader<'_>) -> Result<Self, psio::json::JsonTextError> {
        Err(r.err("An explorer response is output only"))
    }
}
fn batch_summary(b: Batch, kept_from: u64) -> BatchSummary {
    if being_cleaned(&b, kept_from) {
        return BatchSummary::Clean(Cleaning {
            batch: b,
            cleaning: true,
        });
    }
    let transaction = revision_summary(
        &RevisionTable::read()
            .get_index_pk()
            .get(&(b.id, displayed_revision(&b)))
            .expect(NO_REVISION),
    );
    let revisions: Vec<_> = (0..=b.current_revision)
        .filter_map(|n| RevisionTable::read().get_index_pk().get(&(b.id, n)))
        .map(|r| RevisionItem {
            revision: r.revision,
            txid: r.plan.txid,
            ready: !r.raw.is_empty(),
        })
        .collect();
    BatchSummary::Active(ActiveBatch {
        batch: b,
        transaction,
        revisions,
    })
}

#[derive(psio::JsonText)]
struct Provider {
    signer: u8,
    provider: AccountNumber,
    requested: u32,
    signed: u32,
    total: u32,
    gathered: bool,
}
#[derive(psio::JsonText)]
struct Proof {
    signer: u8,
    request: u64,
    published: bool,
    hash: Option<String>,
}
#[derive(psio::JsonText)]
struct InputDetail {
    input: btcbridge_core::Input,
    signatures: Vec<Proof>,
    utxo: Option<Utxo>,
}
#[derive(psio::JsonText)]
struct BatchDetail {
    batch: Batch,
    transaction: RevisionSummary,
    raw: String,
    unsigned: String,
    providers: Vec<Provider>,
    inputs: Vec<InputDetail>,
    withdrawals: Vec<Withdrawal>,
    revisions: Vec<RevisionSummary>,
    required: u8,
    available: u8,
}
fn batch_detail(id: u32) -> Result<String, String> {
    // "Unknown batch": no batch has this number, or its own row was cleaned up, its last.
    let b = BatchTable::read()
        .get_index_pk()
        .get(&id)
        .ok_or("Unknown batch")?;
    if being_cleaned(&b, kept_from()) {
        return Ok(to_json(&Cleaning {
            batch: b,
            cleaning: true,
        }));
    }
    let active_revision = displayed_revision(&b);
    let revision = RevisionTable::read()
        .get_index_pk()
        .get(&(id, active_revision))
        .expect(NO_REVISION);
    let transaction = revision_summary(&revision);
    let plan = revision.plan;
    let links: Vec<_> = SigningLinkTable::read()
        .get_index_pk()
        .range((id, active_revision, 0, 0)..=(id, active_revision, 2, u32::MAX))
        .collect();
    let requests: Vec<_> = links
        .iter()
        .filter_map(|l| signing::Wrapper::call().findRequest(l.request))
        .collect();
    let providers: Vec<_> = CustodyKeyTable::read()
        .get_index_pk()
        .iter()
        .map(|key| {
            let signer_links: Vec<_> = links.iter().filter(|l| l.signer == key.signer).collect();
            let signed = signer_links
                .iter()
                .filter(|l| {
                    requests
                        .iter()
                        .any(|r| r.id == l.request && !r.signature.is_empty())
                })
                .count();
            Provider {
                signer: key.signer,
                provider: key.provider,
                requested: signer_links.len() as u32,
                signed: signed as u32,
                total: plan.inputs.len() as u32,
                gathered: SignatureTable::read()
                    .get_index_pk()
                    .get(&(id, active_revision, key.signer))
                    .is_some(),
            }
        })
        .collect();
    let inputs: Vec<_> = plan
        .inputs
        .into_iter()
        .enumerate()
        .map(|(n, i)| {
            let proofs: Vec<_> = links
                .iter()
                .filter(|l| l.input == n as u32)
                .map(|l| {
                    let r = requests.iter().find(|r| r.id == l.request);
                    Proof {
                        signer: l.signer,
                        request: l.request,
                        published: r.is_some_and(|r| !r.signature.is_empty()),
                        hash: r.map(|r| btcbridge_core::hex::encode(r.hash)),
                    }
                })
                .collect();
            InputDetail {
                utxo: UtxoTable::read().get_index_pk().get(&i.id()),
                input: i,
                signatures: proofs,
            }
        })
        .collect();
    let revisions: Vec<_> = (0..=b.current_revision)
        .filter_map(|n| RevisionTable::read().get_index_pk().get(&(id, n)))
        .map(|r| revision_summary(&r))
        .collect();
    let withdrawals: Vec<_> = b
        .requests
        .iter()
        .filter_map(|id| RequestTable::read().get_index_pk().get(id))
        .collect();
    Ok(to_json(&BatchDetail {
        batch: b,
        transaction,
        raw: btcbridge_core::hex::encode(&revision.raw),
        unsigned: btcbridge_core::hex::encode(&plan.unsigned),
        providers,
        inputs,
        withdrawals,
        revisions,
        required: 2,
        available: 3,
    }))
}
pub fn serve(path: &str, query: &str) -> Option<HttpReply> {
    if !path.starts_with("/explorer/") && path != "/deposit-address" {
        return None;
    }
    let result = (|| -> Result<String, String> {
        let q = parameters(query)?;
        let limit = q
            .get("limit")
            .map(|v| v.parse::<usize>())
            .transpose()
            .map_err(|_| "Invalid page size")?
            .unwrap_or(if path == "/explorer/batches" { 5 } else { 25 });
        if !(1..=50).contains(&limit) {
            return Err("Page size must be between 1 and 50".into());
        }
        let owner = q
            .get("owner")
            .map(|v| AccountNumber::from_exact(v).map_err(|_| "Invalid account"))
            .transpose()?;
        let after = q.get("cursor");
        match path {
            "/deposit-address" => {
                let script = q.get("script").ok_or("Missing output script")?;
                if script.len() != 68 || !script.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Ok(to_json(&None::<DepositAddress>));
                }
                let row = ScriptTable::read()
                    .get_index_pk()
                    .get(&ScriptBytes::from_text(script).ok_or("Invalid output script")?)
                    .filter(|s| s.branch == 0)
                    .and_then(|s| AddressTable::read().get_index_pk().get(&s.index));
                Ok(to_json(&row))
            }
            "/explorer/utxos" => {
                let status = q.get("status").map(String::as_str).unwrap_or("all");
                let rows = if status == "all" {
                    let start = after
                        .map(|s| key_cursor(s))
                        .transpose()?
                        .unwrap_or_default();
                    UtxoTable::read()
                        .get_index_pk()
                        .range(start..)
                        .filter(|r| after.is_none() || r.id > start)
                        .take(limit + 1)
                        .collect::<Vec<_>>()
                } else {
                    let status: u8 = status.parse().map_err(|_| "Invalid UTXO status")?;
                    if status > 2 {
                        return Err("Invalid UTXO status".into());
                    }
                    let (height, id) = after
                        .map(|s| height_cursor(s))
                        .transpose()?
                        .unwrap_or((0, OutputId::default()));
                    UtxoTable::read()
                        .get_index_by_status()
                        .range((status, height, id)..=(status, u32::MAX, OutputId::MAX))
                        .filter(|u| after.is_none() || (u.height, u.id) > (height, id))
                        .take(limit + 1)
                        .collect::<Vec<_>>()
                };
                let next = if rows.len() > limit {
                    rows.get(limit - 1).map(|r| {
                        if status == "all" {
                            format!("{}-{:08x}", r.id.txid, r.id.vout)
                        } else {
                            cursor(r.height, &r.id)
                        }
                    })
                } else {
                    None
                };
                let rows: Vec<_> = rows
                    .into_iter()
                    .take(limit)
                    .map(|u| {
                        let address = if u.branch == 0 {
                            AddressTable::read().get_index_pk().get(&u.index)
                        } else {
                            None
                        };
                        OutputRow { utxo: u, address }
                    })
                    .collect();
                Ok(to_json(&Page { rows, next }))
            }
            // A credited deposit's receipt: its row. `null`: never credited, or credited more than
            // 548 days ago and cleaned up since. (Whether an output was ever credited is its
            // `UtxoTable` row's to say, which is never removed: `/outpoint`, `/explorer/utxos`.)
            "/explorer/deposit" => {
                Ok(to_json(&DepositTable::read().get_index_pk().get(
                    &key_cursor(q.get("outpoint").ok_or("Missing outpoint")?)?,
                )))
            }
            "/explorer/transaction" => {
                let txid = q.get("txid").ok_or("Missing transaction ID")?;
                if txid.len() != 64 || !txid.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err("Invalid transaction ID".into());
                }
                Ok(to_json(&TxTable::read().get_index_pk().get(
                    &Hash32::from_text(txid).ok_or("Invalid transaction ID")?,
                )))
            }
            // Credited deposits' receipts, newest first by the height of the Bitcoin block the
            // deposit is in (then by output id), all or one account's. The cursor is the last
            // row's `<height>-<txid>-<output, 8 hex digits>`. A receipt that was cleaned up is
            // not listed.
            "/explorer/deposits" => {
                use std::ops::Bound::*;
                let end = after.map(|s| height_cursor(s)).transpose()?;
                let rows = if let Some(owner) = owner {
                    DepositTable::read()
                        .get_index_by_owner()
                        .range((
                            Included((owner, 0, OutputId::default())),
                            end.map_or(Included((owner, u32::MAX, OutputId::MAX)), |(h, k)| {
                                Excluded((owner, h, k))
                            }),
                        ))
                        .rev()
                        .take(limit + 1)
                        .collect::<Vec<_>>()
                } else {
                    DepositTable::read()
                        .get_index_by_height()
                        .range((Unbounded, end.map_or(Unbounded, Excluded)))
                        .rev()
                        .take(limit + 1)
                        .collect::<Vec<_>>()
                };
                Ok(page(rows, limit, |r| cursor(r.height, &r.id)))
            }
            // THE REQUESTS THAT ARE FINISHED, paid and cancelled, THE ONE THAT FINISHED LAST
            // FIRST (of one second, the newest number first), each as `retired_request` says:
            // everybody's, or with `owner` one account's. A finished request that was cleaned
            // up is not listed. Either way it is ONE RANGE OF ONE INDEX, read from its end, a
            // page and one row more (which says whether there is a next page): no row is
            // looked at that is not answered, and an open request, whose time is 0, is below
            // both ranges. The cursor is the last row answered, `<finished>-<number>`: the
            // next page is what is below it in the index, so a second's requests are neither
            // skipped nor repeated where a page ends among them.
            "/explorer/retired" => {
                let end = after
                    .map(|s| finished_cursor(s))
                    .transpose()?
                    .unwrap_or((u64::MAX, u64::MAX));
                let mut rows: Vec<Withdrawal> = match owner {
                    // `by_owner_open` (owner, time finished, number), after the account's
                    // open ones.
                    Some(owner) => RequestTable::read()
                        .get_index_by_owner_open()
                        .range((owner, 1, 0)..(owner, end.0, end.1))
                        .rev()
                        .take(limit + 1)
                        .collect(),
                    // `by_finished` (time finished, number), after everybody's open ones.
                    None => RequestTable::read()
                        .get_index_by_finished()
                        .range((1, 0)..end)
                        .rev()
                        .take(limit + 1)
                        .collect(),
                };
                let more = rows.len() > limit;
                rows.truncate(limit);
                let next = rows
                    .last()
                    .filter(|_| more)
                    .map(|r| format!("{}-{}", r.finished, r.id));
                Ok(to_json(&Page {
                    rows: rows.into_iter().map(retired_request).collect(),
                    next,
                }))
            }
            "/explorer/withdrawals" => {
                let end = after
                    .map(|s| s.parse::<u64>())
                    .transpose()
                    .map_err(|_| "Invalid cursor")?
                    .unwrap_or(u64::MAX);
                let rows = if let Some(owner) = owner {
                    RequestTable::read()
                        .get_index_by_owner()
                        .range(..(owner, end))
                        .rev()
                        .take_while(|r| r.owner == owner)
                        .take(limit + 1)
                        .collect::<Vec<_>>()
                } else {
                    RequestTable::read()
                        .get_index_pk()
                        .range(..end)
                        .rev()
                        .take(limit + 1)
                        .collect::<Vec<_>>()
                };
                let next = if rows.len() > limit {
                    rows.get(limit - 1).map(|r| r.id.to_string())
                } else {
                    None
                };
                // (`batch`: null for a request in no batch, and for one whose batch's own row
                // was cleaned up.)
                let kept_from = kept_from();
                let rows: Vec<_> = rows
                    .into_iter()
                    .take(limit)
                    .map(|w| {
                        let batch = if w.batch != 0 {
                            BatchTable::read()
                                .get_index_pk()
                                .get(&w.batch)
                                .map(|b| batch_summary(b, kept_from))
                        } else {
                            None
                        };
                        WithdrawalRow {
                            withdrawal: w,
                            batch,
                        }
                    })
                    .collect();
                Ok(to_json(&Page { rows, next }))
            }
            "/explorer/batches" => {
                if limit > 10 {
                    return Err("Batch page size must be between 1 and 10".into());
                }
                let end = after
                    .map(|s| s.parse::<u32>())
                    .transpose()
                    .map_err(|_| "Invalid cursor")?
                    .unwrap_or(u32::MAX);
                let status = q.get("status").map(String::as_str).unwrap_or("0");
                let rows = if status == "all" {
                    BatchTable::read()
                        .get_index_pk()
                        .range(..end)
                        .rev()
                        .take(limit + 1)
                        .collect::<Vec<_>>()
                } else {
                    let status: u8 = status.parse().map_err(|_| "Invalid batch status")?;
                    if status > 1 {
                        return Err("Invalid batch status".into());
                    }
                    BatchTable::read()
                        .get_index_by_status()
                        .range(..(status, end))
                        .rev()
                        .take_while(|b| b.status == status)
                        .take(limit + 1)
                        .collect::<Vec<_>>()
                };
                let next = if rows.len() > limit {
                    rows.get(limit - 1).map(|r| r.id.to_string())
                } else {
                    None
                };
                let kept_from = kept_from();
                Ok(to_json(&Page {
                    rows: rows
                        .into_iter()
                        .take(limit)
                        .map(|b| batch_summary(b, kept_from))
                        .collect(),
                    next,
                }))
            }
            "/explorer/batch" => batch_detail(
                q.get("id")
                    .ok_or("Missing batch ID")?
                    .parse()
                    .map_err(|_| "Invalid batch ID")?,
            ),
            "/explorer/addresses" => {
                let start = after
                    .map(|s| s.parse::<u32>())
                    .transpose()
                    .map_err(|_| "Invalid cursor")?
                    .unwrap_or(0);
                let rows = if let Some(owner) = owner {
                    AddressTable::read()
                        .get_index_by_owner()
                        .range((owner, start)..=(owner, u32::MAX))
                        .filter(|r| after.is_none() || r.index > start)
                        .take(limit + 1)
                        .collect::<Vec<_>>()
                } else {
                    AddressTable::read()
                        .get_index_pk()
                        .range(start..)
                        .filter(|r| after.is_none() || r.index > start)
                        .take(limit + 1)
                        .collect::<Vec<_>>()
                };
                Ok(page(rows, limit, |r| r.index.to_string()))
            }
            _ => Err("Unknown explorer endpoint".into()),
        }
    })();
    let (status, body) = match result {
        Ok(v) => (200, v),
        Err(error) => (400, to_json(&crate::ErrorBody { error })),
    };
    Some(HttpReply {
        status,
        contentType: "application/json".into(),
        body: body.into_bytes().into(),
        headers: vec![HttpHeader {
            name: "Cache-Control".into(),
            value: "no-store".into(),
        }],
    })
}
