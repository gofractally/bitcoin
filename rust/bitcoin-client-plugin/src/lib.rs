//! THE BITCOIN APP'S CLIENT PLUGIN: the bridge half of the app, and the
//! way to the wallet's keys.
//!
//! The page (../site) shows two things under one name. A person's own
//! bitcoin is the page's business: it reads Bitcoin from public servers,
//! builds each payment and computes what is to be signed. The WALLET'S
//! KEYS are in the account's vault, and the page's questions about them
//! (`wallet_*`) pass through here to the host unchanged: the host has the
//! vault answer for this app's own keys, for this app's own page, and
//! what comes back is public keys and signatures. What the BRIDGE holds
//! for the account is on this chain, and everything of it goes through
//! this plugin, as the signed-in account. The plugin never sees a key.
//!
//! THE PLUGIN IS THE STORE OF WHAT THE PAGE SHOWS OF THE BRIDGE. A view
//! reads by a LIVE QUERY (`live`, [`live`]): it is handed the answer and
//! then each new answer, and never asks again. What keeps the answers
//! current is the bridge's own UI events, which the plugin follows, and
//! the wallet's word on what the bridge holds for the account. A view
//! DOES five things, each ONE transaction of the bridge's own service
//! (`btc`) that the host signs as the signed-in account: a deposit
//! address, a withdrawal, a cancellation; and, so that a person needs
//! nobody's help for their own deposit, the proof of a payment (with the
//! Bitcoin block headers the relay lacks) and headers alone. What they
//! change comes back to every open view through its queries.
//!
//! Only this app's own view is answered: another app's plugin is refused.

pub use bitcoin_client_api as api;

pub mod live;
mod queries;

use api::{ApiHandler, Bridge, DepositAddress, Mine, VaultKey, VaultSignItem, Withdrawal};
use btcbridge::Wrapper as Service;
use live::{Need, Value};
use psibase::ServiceWrapper;
use psibase_client_plugin::{envelope, host, kind, Error, Result};
use psio::graphql::prepared::Answer;

struct Bitcoin;

/// The most a request may give up in network fees: the service's bound.
const MAX_FEE_CAP: u64 = 10_000_000;

// ---------------------------------------------------------------------------
// WHO IS ASKING
// ---------------------------------------------------------------------------

fn own_view_only() -> Result<()> {
    if host::origin() == host::service() && envelope::is_view(&host::sender()) {
        Ok(())
    } else {
        Err(Error::new("this is for the Bitcoin app's own view"))
    }
}

fn signed_in() -> Result<String> {
    let user = host::user();
    if user.is_empty() {
        return Err(Error::of(kind::NOT_SIGNED_IN, "sign in first"));
    }
    Ok(user)
}

// ---------------------------------------------------------------------------
// WHAT A PERSON TYPED
// ---------------------------------------------------------------------------

/// A Bitcoin address as text: letters and digits only, so that nothing a
/// person types can be anything else on its way. Whether it IS an address
/// of the bridge's network is the service's to say.
pub fn address(text: &str) -> Result<&str> {
    let text = text.trim();
    if text.len() < 14 || text.len() > 90 || !text.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err(Error::new("that is not a Bitcoin address"));
    }
    Ok(text)
}

/// "0.005" from 500000: an amount as a person reads it.
pub fn btc(sats: u64) -> String {
    let whole = sats / 100_000_000;
    let frac = format!("{:08}", sats % 100_000_000);
    let frac = frac.trim_end_matches('0');
    if frac.is_empty() {
        whole.to_string()
    } else {
        format!("{whole}.{frac}")
    }
}

// ---------------------------------------------------------------------------
// READING THE BRIDGE'S QUERY SERVICE
//
// Each read is a prepared PQL query with typed variables. The plugin keeps
// the selected fields as the current state for every open page.
// ---------------------------------------------------------------------------

pub fn query_of(need: &Need, user: &str) -> Result<Vec<u8>> {
    let body = match need {
        Need::Bridge => queries::bridge::Variables {}.request(),
        Need::Mine => {
            if user.is_empty() {
                return Err(Error::new("not an account name"));
            }
            let owner = psibase::AccountNumber::from_exact(user)
                .map_err(|_| Error::new("not an account name"))?;
            queries::mine::Variables { owner }.request()
        }
        Need::Payout(batch) => queries::payout::Variables { batch: *batch }.request(),
        Need::Credited(outpoints) => {
            if outpoints.len() > 32 {
                return Err(Error::new("at most 32 outputs at a time"));
            }
            queries::credited::Variables {
                outpoints: outpoints.clone(),
            }
            .request()
        }
    };
    body.map_err(Error::new)
}

fn checked<T>(answer: std::result::Result<Answer<T>, &'static str>) -> Result<T> {
    match answer.map_err(Error::new)? {
        Answer::Data {
            data: Some(data),
            errors,
        } if errors.is_empty() => Ok(data),
        Answer::Refused(reason) => Err(Error::new(reason)),
        Answer::OtherDefinitions => Err(Error::new("Bitcoin bridge query schema mismatch")),
        _ => Err(Error::new("the bridge refused a field or returned no data")),
    }
}

/// What the query service's answer to a read says.
pub fn value_of(need: &Need, body: &[u8]) -> Result<Value> {
    let unreadable = || Error::new("the bridge's answer could not be read");
    match need {
        Need::Bridge => {
            let raw = checked(queries::bridge::read(body))?.bridge;
            Ok(Value::Bridge(Bridge {
                ready: raw.ready,
                network: raw.network,
                token: raw.token,
                paused: raw.paused,
                reason: raw.reason,
                required: raw.required,
                relay_height: raw.relay_height,
                relay_time: raw.relay_time,
                relay_paused: raw.relay_paused,
                min_deposit: raw.min_deposit,
                min_withdrawal: raw.min_withdrawal,
                service_fee: raw.service_fee,
                deposit_fee_bps: raw.deposit_fee_bps,
                next_fee_bps: raw.next_fee_bps,
                next_fee_at: raw.next_fee_at,
            }))
        }
        Need::Mine => {
            let raw = checked(queries::mine::read(body))?
                .mine
                .ok_or_else(unreadable)?;
            Ok(Value::Mine(Mine {
                held: raw.held,
                addresses: raw
                    .addresses
                    .into_iter()
                    .map(|a| DepositAddress {
                        index: a.index,
                        address: a.address,
                    })
                    .collect(),
                withdrawals: raw
                    .withdrawals
                    .into_iter()
                    .map(|w| {
                        Ok(Withdrawal {
                            id: w.id,
                            address: w.address,
                            amount: w.amount,
                            max_fee: w.max_fee,
                            service_fee: w.service_fee,
                            status: w.status,
                            batch: w.batch,
                            signed: w.signed.try_into().map_err(|_| unreadable())?,
                            txid: w.txid.id.map(hex::encode).unwrap_or_default(),
                            can_cancel: live::can_cancel(w.status),
                        })
                    })
                    .collect::<Result<Vec<_>>>()?,
            }))
        }
        Need::Payout(_) => Ok(Value::Payout(
            checked(queries::payout::read(body))?
                .payout
                .map(|p| hex::encode(p.tx)),
        )),
        Need::Credited(outpoints) => {
            let credited = checked(queries::credited::read(body))?
                .credited
                .ok_or_else(unreadable)?;
            if credited.len() != outpoints.len() {
                return Err(unreadable());
            }
            Ok(Value::Credited(credited))
        }
    }
}

/// Makes one read, for `user`: its value and the block it was read at (0:
/// the node did not say).
pub async fn read(need: &Need, user: &str) -> Result<(Value, u32)> {
    let asked = host::Query::pql(query_of(need, user)?);
    let stamped = host::proxy().read(asked).await?;
    Ok((
        value_of(need, &stamped.body)?,
        stamped.block.map_or(0, |block| block.number),
    ))
}

// ---------------------------------------------------------------------------
// THE COMMANDS
// ---------------------------------------------------------------------------

/// One transaction of one action of the bridge's service. What it changed
/// reaches the views through their live queries: the service's event says
/// it, or, where no events are sent, it is read again.
async fn send(action: psibase::Action) -> Result<()> {
    send_all(vec![action]).await
}

/// One transaction of these actions of the bridge's service, in order.
async fn send_all(actions: Vec<psibase::Action>) -> Result<()> {
    let mut transaction = host::transaction();
    for action in actions {
        transaction.add(action.method.to_string(), action.rawData.into());
    }
    transaction.submit().await?;
    live::own_command();
    Ok(())
}

// ---------------------------------------------------------------------------
// BRINGING YOUR OWN PROOF
//
// What the page read from a Bitcoin server is a stranger's word. Nothing of
// it is believed here: it is checked to be hex of the right length, so that
// what is signed is what was meant, and the chain checks what it says.
// ---------------------------------------------------------------------------

/// The most headers one transaction brings: the relay's own bound.
pub const MAX_HEADERS: usize = 32;
/// The most siblings a Merkle branch has: the service's own bound.
pub const MAX_SIBLINGS: usize = 32;
/// The largest transaction the bridge reads, in bytes.
pub const MAX_RAW: usize = 400_000;

/// The Bitcoin RPC boundary is the only place proofs use display hex.
/// Decode directly into fixed fields and flip display-order hashes once.
fn field<const N: usize>(text: &str, what: &str) -> Result<[u8; N]> {
    let mut bytes = [0; N];
    hex::decode_to_slice(text.trim(), &mut bytes)
        .map_err(|_| Error::new(format!("that is not {what}")))?;
    Ok(bytes)
}
fn hash(text: &str) -> Result<[u8; 32]> {
    let mut bytes = field::<32>(text, "a Bitcoin hash")?;
    bytes.reverse();
    Ok(bytes)
}

/// Block headers as the relay takes them: each 80 bytes, at most 32.
pub fn headers_checked(headers: &[String]) -> Result<Vec<[u8; 80]>> {
    if headers.len() > MAX_HEADERS {
        return Err(Error::new("At most 32 block headers at a time."));
    }
    headers
        .iter()
        .map(|h| field(h, "a Bitcoin block header"))
        .collect()
}

/// The actions that bring headers alone, and the sentence for them.
pub fn bringing(headers: &[String]) -> Result<(Vec<psibase::Action>, String)> {
    let headers = headers_checked(headers)?;
    if headers.is_empty() {
        return Err(Error::new("There is no block header to bring."));
    }
    let said = brought(headers.len());
    Ok((vec![Service::pack().relayHeaders(headers)], said))
}

fn brought(count: usize) -> String {
    format!(
        "Brought {count} Bitcoin block header{} to the relay",
        if count == 1 { "" } else { "s" }
    )
}

/// What a proof names, checked as far as this side can: the headers the
/// relay lacks, the transaction, its block, and its Merkle branch.
struct Proof {
    headers: Vec<[u8; 80]>,
    raw: Vec<u8>,
    block: [u8; 32],
    siblings: Vec<[u8; 32]>,
}

fn proof_checked(headers: &[String], raw: &str, block: &str, siblings: &[String]) -> Result<Proof> {
    let headers = headers_checked(headers)?;
    let raw = raw.trim();
    if raw.is_empty() || raw.len() > MAX_RAW * 2 {
        return Err(Error::new("that is not a Bitcoin transaction"));
    }
    let raw = hex::decode(raw).map_err(|_| Error::new("that is not a Bitcoin transaction"))?;
    let block = hash(block)?;
    if siblings.len() > MAX_SIBLINGS {
        return Err(Error::new(
            "That is not a Merkle branch of a Bitcoin block.",
        ));
    }
    let siblings = siblings
        .iter()
        .map(|s| hash(s))
        .collect::<Result<Vec<_>>>()?;
    Ok(Proof {
        headers,
        raw,
        block,
        siblings,
    })
}

/// The headers the relay lacks first (if any), then `proof`: and the
/// sentence that says what was done (`what`: "the deposit").
fn headers_then(
    headers: Vec<[u8; 80]>,
    proof: psibase::Action,
    what: &str,
) -> (Vec<psibase::Action>, String) {
    let mut actions = Vec::new();
    let mut said = format!("Proved {what}");
    if !headers.is_empty() {
        said = format!("{} and proved {what}", brought(headers.len()));
        actions.push(Service::pack().relayHeaders(headers));
    }
    actions.push(proof);
    (actions, said)
}

/// The actions that prove a payment to a deposit address, checked as far
/// as this side can: the headers the relay lacks first (if any), then the
/// proof. And the sentence that says what was done.
pub fn proving(
    headers: &[String],
    raw: &str,
    block: &str,
    siblings: &[String],
    position: u32,
    vout: u32,
) -> Result<(Vec<psibase::Action>, String)> {
    let p = proof_checked(headers, raw, block, siblings)?;
    Ok(headers_then(
        p.headers,
        Service::pack().deposit(p.raw, p.block, p.siblings, position, vout),
        "the deposit",
    ))
}

/// The actions that prove a batch's payment is in a Bitcoin block: the
/// headers the relay lacks first (if any), then the proof. And the
/// sentence that says what was done.
pub fn proving_payout(
    headers: &[String],
    raw: &str,
    block: &str,
    siblings: &[String],
    position: u32,
) -> Result<(Vec<psibase::Action>, String)> {
    let p = proof_checked(headers, raw, block, siblings)?;
    Ok(headers_then(
        p.headers,
        Service::pack().complete(p.raw, p.block, p.siblings, position),
        "the payment",
    ))
}

/// A withdrawal as asked, checked as far as this side can: the action,
/// and the sentence that says what was done.
pub fn withdrawing(to: &str, amount: u64, max_fee: u64) -> Result<(psibase::Action, String)> {
    let to = address(to)?;
    if amount == 0 {
        return Err(Error::new("Enter an amount."));
    }
    if max_fee == 0 || max_fee > MAX_FEE_CAP {
        return Err(Error::new(
            "The most you will pay in network fees is between 1 and 10,000,000 satoshis.",
        ));
    }
    Ok((
        Service::pack().withdraw(to.to_string(), amount, max_fee),
        format!(
            "Asked the bridge to pay {} bitcoin to {to}, with at most {} in network fees",
            btc(amount),
            btc(max_fee)
        ),
    ))
}

/// The account's newest deposit address: as it is kept for the open
/// queries, or (nothing kept) by one read. None: it has none.
async fn newest_address(user: &str) -> Result<Option<String>> {
    if let Some(kept) = live::newest_address() {
        return Ok(kept);
    }
    match read(&Need::Mine, user).await?.0 {
        Value::Mine(mine) => Ok(mine.addresses.first().map(|a| a.address.clone())),
        _ => Err(Error::new("the bridge's answer could not be read")),
    }
}

impl ApiHandler for Bitcoin {
    async fn login(&self, _user: String, _service: String, _chain: String) -> Result<()> {
        // Another account: every open query is answered for who is signed
        // in, and the service's events are followed for them.
        live::all_changed();
        live::start();
        Ok(())
    }

    async fn live(&self, query: Vec<u8>) -> Result<psibase_client_plugin::live::Live> {
        live::serve(query).await
    }

    async fn deposit_address(&self) -> Result<String> {
        own_view_only()?;
        let user = signed_in()?;
        if let Some(have) = newest_address(&user).await? {
            return Ok(have);
        }
        send(Service::pack().newAddress()).await?;
        // The address the transaction made: one read, which no node
        // answers at a block before the one the transaction was applied
        // in. (An open query has it from the service's event.)
        match read(&Need::Mine, &user).await?.0 {
            Value::Mine(mine) => mine.addresses.first().map(|a| a.address.clone()),
            _ => None,
        }
        .ok_or_else(|| Error::new("The address was made. Open this page again to see it."))
    }

    async fn withdraw(&self, address: String, amount: u64, max_fee: u64) -> Result<String> {
        own_view_only()?;
        signed_in()?;
        let (action, did) = withdrawing(&address, amount, max_fee)?;
        send(action).await?;
        Ok(did)
    }

    async fn cancel(&self, request: u64) -> Result<String> {
        own_view_only()?;
        signed_in()?;
        send(Service::pack().cancel(request)).await?;
        Ok(format!("Cancelled withdrawal {request}"))
    }

    async fn prove_deposit(
        &self,
        headers: Vec<String>,
        raw: String,
        block: String,
        siblings: Vec<String>,
        position: u32,
        vout: u32,
    ) -> Result<String> {
        own_view_only()?;
        signed_in()?;
        let (actions, did) = proving(&headers, &raw, &block, &siblings, position, vout)?;
        send_all(actions).await?;
        live::own_proof();
        Ok(did)
    }

    async fn bring_headers(&self, headers: Vec<String>) -> Result<String> {
        own_view_only()?;
        signed_in()?;
        let (actions, did) = bringing(&headers)?;
        send_all(actions).await?;
        Ok(did)
    }

    async fn prove_payout(
        &self,
        headers: Vec<String>,
        raw: String,
        block: String,
        siblings: Vec<String>,
        position: u32,
    ) -> Result<String> {
        own_view_only()?;
        signed_in()?;
        let (actions, did) = proving_payout(&headers, &raw, &block, &siblings, position)?;
        // (The withdrawals it settles leave the account's list by the
        // service's own word, or, where no events are sent, by the read
        // `send_all` asks for.)
        send_all(actions).await?;
        Ok(did)
    }

    // The wallet's keys: this app's own view asks, the host answers. (The
    // host itself refuses these outside a call this app's own page began.)

    async fn wallet_status(&self) -> Result<u8> {
        own_view_only()?;
        host::vault_status().await
    }

    async fn wallet_xpub(&self, key: VaultKey) -> Result<Vec<u8>> {
        own_view_only()?;
        host::vault_xpub(key).await
    }

    async fn wallet_sign(&self, items: Vec<VaultSignItem>) -> Result<Vec<Vec<u8>>> {
        own_view_only()?;
        host::vault_sign(items).await
    }

    async fn wallet_names(&self) -> Result<Vec<String>> {
        own_view_only()?;
        host::vault_names().await
    }

    async fn wallet_ticket(&self, kind: u8, seed: String) -> Result<String> {
        own_view_only()?;
        host::vault_ticket(kind, &seed).await
    }
}

psibase_client_plugin::export! {
    // (It answers live queries: a request answered more than once.)
    contract: 2,
    interfaces: [api::api::Tag],
    tables: [],
    dispatch: |m: psibase_client_plugin::Incoming| async move {
        api::api_dispatch(&Bitcoin, &m.method, &m.body).await
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_amount_is_said_as_a_person_reads_it() {
        assert_eq!(btc(500_000), "0.005");
        assert_eq!(btc(100_000_000), "1");
        assert_eq!(btc(123_456_789), "1.23456789");
        assert_eq!(btc(0), "0");
    }

    /// The wallet writes an amount with the token's eight places; the
    /// plugin holds satoshis.
    #[test]
    fn an_amount_of_the_wallets_is_read_exactly_as_satoshis() {
        assert_eq!(live::satoshis("0.00990000"), Some(990_000));
        assert_eq!(
            live::satoshis("21000000.00000000"),
            Some(2_100_000_000_000_000)
        );
        assert_eq!(live::satoshis("1"), Some(100_000_000));
        assert_eq!(live::satoshis("0.5"), Some(50_000_000));
        assert_eq!(live::satoshis("0"), Some(0));
        for bad in ["", ".5", "1.123456789", "-1", "1e3", "1,5", " 1"] {
            assert_eq!(live::satoshis(bad), None, "{bad:?} was taken as an amount");
        }
    }

    fn wire(data: Vec<u8>) -> Vec<u8> {
        let mut response = vec![0];
        response.extend((data.len() as u32).to_le_bytes());
        response.extend(data);
        response.extend(psio::to_pssz(&Vec::<psio::graphql::FieldError>::new()));
        response
    }

    #[test]
    fn all_64_bits_of_the_balance_survive_a_binary_reply() {
        let body = wire(psio::to_pssz(&queries::mine::Data {
            mine: Some(queries::mine::DataMine {
                held: u64::MAX,
                addresses: vec![],
                withdrawals: vec![],
            }),
        }));
        let Value::Mine(mine) = value_of(&Need::Mine, &body).unwrap() else {
            unreachable!()
        };
        assert_eq!(mine.held, u64::MAX);
        for n in 0..body.len() {
            assert!(value_of(&Need::Mine, &body[..n]).is_err());
        }
    }

    #[test]
    fn nothing_a_person_types_as_an_address_can_end_a_string() {
        assert!(address("bcrt1qw508d6qejxtdg4y5r3zarvary0c5xw7kygt080").is_ok());
        for bad in [
            "",
            "short",
            "bc1q\"} evil {",
            "bc1q w508d6qejxtdg4y5r3zarvary0c5xw7k",
        ] {
            assert!(address(bad).is_err(), "{bad:?} was taken as an address");
        }
    }

    #[test]
    fn a_withdrawal_is_the_services_action_with_the_figures_asked() {
        let to = "bcrt1qw508d6qejxtdg4y5r3zarvary0c5xw7kygt080";
        let (action, did) = withdrawing(to, 500_000, 10_000).unwrap();
        assert_eq!(action.method.to_string(), "withdraw");
        let expected = Service::pack().withdraw(to.to_string(), 500_000, 10_000);
        assert_eq!(action.rawData.to_vec(), expected.rawData.to_vec());
        assert_eq!(
            did,
            format!("Asked the bridge to pay 0.005 bitcoin to {to}, with at most 0.0001 in network fees")
        );
        assert!(withdrawing(to, 0, 10_000).is_err());
        assert!(withdrawing(to, 500_000, 0).is_err());
        assert!(withdrawing(to, 500_000, 10_000_001).is_err());
    }

    /// A proof is the headers the relay lacks and then the deposit, in
    /// that order, in the service's own actions; and nothing that is not
    /// hex of the right length is signed.
    #[test]
    fn a_proof_is_the_headers_first_and_then_the_deposit() {
        let header = "0a".repeat(80);
        let (raw, block, sibling) = (
            "02000000".to_string() + &"ab".repeat(60),
            "CD".repeat(32),
            "ef".repeat(32),
        );
        let (actions, did) = proving(
            &[header.clone(), header.clone()],
            &raw,
            &block,
            &[sibling.clone()],
            1,
            0,
        )
        .unwrap();
        let methods: Vec<String> = actions.iter().map(|a| a.method.to_string()).collect();
        // (A method's name as the chain compresses it: without capitals.)
        assert_eq!(methods, ["relayheaders", "deposit"]);
        assert_eq!(
            actions[0].rawData.to_vec(),
            Service::pack()
                .relayHeaders(vec![[0x0a; 80]; 2])
                .rawData
                .to_vec()
        );
        // Verify internal byte order with a non-symmetric Bitcoin display ID.
        let mut expected = [0; 32];
        expected[31] = 1;
        assert_eq!(hash(&format!("01{}", "00".repeat(31))).unwrap(), expected);
        assert_eq!(
            actions[1].rawData.to_vec(),
            Service::pack()
                .deposit(
                    hex::decode(&raw).unwrap(),
                    [0xcd; 32],
                    vec![[0xef; 32]],
                    1,
                    0
                )
                .rawData
                .to_vec()
        );
        assert_eq!(
            did,
            "Brought 2 Bitcoin block headers to the relay and proved the deposit"
        );
        // The relay has the blocks: the proof alone.
        let (actions, did) = proving(&[], &raw, &block, &[sibling.clone()], 1, 0).unwrap();
        assert_eq!(actions.len(), 1);
        assert_eq!(did, "Proved the deposit");
        // Headers alone.
        let (actions, did) = bringing(&[header.clone()]).unwrap();
        assert_eq!(actions[0].method.to_string(), "relayheaders");
        assert_eq!(did, "Brought 1 Bitcoin block header to the relay");
        assert!(bringing(&[]).is_err());

        let many = vec![header.clone(); MAX_HEADERS + 1];
        assert!(proving(&many, &raw, &block, &[], 0, 0).is_err());
        assert!(bringing(&many).is_err());
        for bad in [
            "",
            "0a",
            &"0a".repeat(81),
            &"zz".repeat(80),
            &format!("{}\"}}", "0a".repeat(79)),
        ] {
            assert!(
                bringing(&[bad.to_string()]).is_err(),
                "{bad:?} was taken as a header"
            );
        }
        assert!(proving(&[], "", &block, &[], 0, 0).is_err());
        assert!(proving(&[], "abc", &block, &[], 0, 0).is_err());
        assert!(proving(&[], &raw, "cd", &[], 0, 0).is_err());
        assert!(proving(&[], &raw, &block, &["ef".to_string()], 0, 0).is_err());
        assert!(proving(
            &[],
            &raw,
            &block,
            &vec![sibling.clone(); MAX_SIBLINGS + 1],
            0,
            0
        )
        .is_err());

        // A batch's payment is proven the same way: headers first.
        let (actions, did) =
            proving_payout(&[header.clone()], &raw, &block, &[sibling.clone()], 1).unwrap();
        let methods: Vec<String> = actions.iter().map(|a| a.method.to_string()).collect();
        assert_eq!(methods, ["relayheaders", "complete"]);
        assert_eq!(
            actions[1].rawData.to_vec(),
            Service::pack()
                .complete(hex::decode(&raw).unwrap(), [0xcd; 32], vec![[0xef; 32]], 1)
                .rawData
                .to_vec()
        );
        assert_eq!(
            did,
            "Brought 1 Bitcoin block header to the relay and proved the payment"
        );
        let (actions, did) = proving_payout(&[], &raw, &block, &[sibling], 1).unwrap();
        assert_eq!(actions.len(), 1);
        assert_eq!(did, "Proved the payment");
        assert!(proving_payout(&many, &raw, &block, &[], 0).is_err());
        assert!(proving_payout(&[], "abc", &block, &[], 0).is_err());
    }

    #[test]
    fn what_is_an_accounts_own_is_read_from_the_query_services_answer() {
        use queries::mine::*;
        let withdrawal = |status| DataMineWithdrawals {
            id: 2,
            address: "bcrt1qto".into(),
            amount: 500000,
            max_fee: 10000,
            service_fee: 100,
            status,
            batch: 1,
            signed: 2,
            txid: btcbridge::wire::PlannedTx {
                id: Some([0xab; 32]),
            },
        };
        let body = wire(psio::to_pssz(&Data {
            mine: Some(DataMine {
                held: 999000,
                addresses: vec![DataMineAddresses {
                    index: 3,
                    address: "bcrt1qnew".into(),
                }],
                withdrawals: vec![withdrawal(1), withdrawal(0)],
            }),
        }));
        let Value::Mine(mine) = value_of(&Need::Mine, &body).unwrap() else {
            unreachable!()
        };
        assert_eq!(mine.held, 999_000);
        assert_eq!(mine.addresses[0].address, "bcrt1qnew");
        let in_batch = &mine.withdrawals[0];
        assert_eq!(
            (in_batch.batch, in_batch.signed, in_batch.can_cancel),
            (1, 2, false)
        );
        assert!(mine.withdrawals[1].can_cancel);
    }

    #[test]
    fn a_refusal_of_the_query_service_is_a_failure_not_an_empty_answer() {
        assert!(value_of(&Need::Mine, b"refused").is_err());
        assert!(value_of(&Need::Bridge, &[2]).is_err());
        assert!(value_of(&Need::Bridge, b"{}").is_err());
        let reply = wire(psio::to_pssz(&queries::credited::Data {
            credited: Some(vec![true]),
        }));
        assert!(value_of(
            &Need::Credited(vec![
                btcbridge::wire::CreditPoint {
                    txid: [0xab; 32],
                    vout: 0
                };
                2
            ]),
            &reply
        )
        .is_err());
    }

    #[test]
    fn requests_use_prepared_queries_and_typed_parameters() {
        let asked = query_of(&Need::Mine, "alice").unwrap();
        assert!(asked.starts_with(&queries::mine::SIGNATURE.to_le_bytes()));
        assert_eq!(&asked[8..8 + queries::mine::PQL.len()], queries::mine::PQL);
        assert!(query_of(&Need::Mine, "").is_err());
        assert!(query_of(&Need::Mine, "a\") { held } evil(x: \"").is_err());
        let txid = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";
        let asked = live::outpoint_asked(&format!("{}:1", txid.to_uppercase())).unwrap();
        assert_eq!(asked.vout, 1);
        assert_eq!(hex::encode(asked.txid), txid);
        let request = query_of(&Need::Credited(vec![asked]), "").unwrap();
        assert!(request.starts_with(&queries::credited::SIGNATURE.to_le_bytes()));
        for bad in [
            "",
            "ab:0",
            &format!("{txid}"),
            &format!("{txid}:"),
            &format!("{txid}:x"),
            &format!("{txid}:1\") {{"),
        ] {
            assert!(
                live::outpoint_asked(bad).is_err(),
                "{bad:?} was taken as an output"
            );
        }
    }
}
