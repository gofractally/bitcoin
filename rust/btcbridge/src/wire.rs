//! PQL parameters and values. Keep the HTTP spelling of Bitcoin IDs,
//! output indices and transactions while using bytes between Wasm modules.
use btcbridge_core::hex;
use psio::json::TextForm;
use std::fmt::Write;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    psio::PsszPack,
    psio::PsszUnpack,
    psio::ToPsszSchema,
)]
#[psio(definition_will_not_change)]
pub struct CreditPoint {
    pub txid: [u8; 32],
    pub vout: u32,
}
impl TextForm for CreditPoint {
    fn to_text(&self, out: &mut String) {
        write!(out, "{}:{}", hex::encode(self.txid), self.vout).unwrap();
    }
    fn from_text(text: &str) -> Option<Self> {
        let (id, n) = text.split_once(':')?;
        if n.is_empty() || n.len() > 10 || !n.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let mut txid = [0; 32];
        hex::decode_to_slice(id, &mut txid).ok()?;
        Some(Self {
            txid,
            vout: n.parse().ok()?,
        })
    }
}
psio::json_text_form!(CreditPoint);
psio::graphql_scalar!(CreditPoint as "CreditPoint");

#[derive(Clone, Debug, PartialEq, psio::PsszPack, psio::PsszUnpack, psio::ToPsszSchema)]
pub struct PayoutBytes {
    pub tx: Vec<u8>,
}
impl TextForm for PayoutBytes {
    fn to_text(&self, out: &mut String) {
        out.push_str(&hex::encode(&self.tx));
    }
    fn from_text(text: &str) -> Option<Self> {
        if text.len() > 800_000 {
            return None;
        }
        Some(Self {
            tx: hex::decode(text).ok()?,
        })
    }
}
psio::json_text_form!(PayoutBytes);
psio::graphql_scalar!(PayoutBytes as "PayoutBytes");

#[derive(
    Clone, Debug, Default, PartialEq, psio::PsszPack, psio::PsszUnpack, psio::ToPsszSchema,
)]
pub struct PlannedTx {
    pub id: Option<[u8; 32]>,
}
impl TextForm for PlannedTx {
    fn to_text(&self, out: &mut String) {
        if let Some(id) = self.id {
            out.push_str(&hex::encode(id));
        }
    }
    fn from_text(text: &str) -> Option<Self> {
        if text.is_empty() {
            return Some(Self::default());
        }
        let mut id = [0; 32];
        hex::decode_to_slice(text, &mut id).ok()?;
        Some(Self { id: Some(id) })
    }
}
psio::json_text_form!(PlannedTx);
psio::graphql_scalar!(PlannedTx as "PlannedTx");
