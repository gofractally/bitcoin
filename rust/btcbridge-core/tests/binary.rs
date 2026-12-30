//! The explorer keeps Bitcoin's display convention, while PSSZ rows and
//! keys use fixed bytes for IDs. Key order is part of input selection.
use bitcoin::{hashes::Hash, Txid};
use btcbridge_core::{Hash32, OutputId, PaymentId, ScriptBytes};
use psio::{json::TextForm, pssz_view::PsszView};

#[test]
fn bitcoin_ids_keep_display_order_and_external_spelling() {
    let raw = std::array::from_fn(|i| i as u8);
    let btc = Txid::from_byte_array(raw);
    let id = Hash32::from_id(btc);
    assert_eq!(id.to_string(), btc.to_string());
    assert_eq!(Hash32::from_text(&btc.to_string().to_uppercase()), Some(id));
    assert_eq!(id.as_id(), btc);
    assert_eq!(psio::to_json(&id), format!(r#""{btc}""#));
    assert_eq!(psio::to_pssz(&id).len(), 32);
    assert_eq!(psio::to_json(&PaymentId::default()), r#""""#);
    assert_eq!(
        psio::to_json(&PaymentId { paid: Some(id) }),
        psio::to_json(&id)
    );
    assert_ne!(
        psio::to_pssz(&PaymentId::default()),
        psio::to_pssz(&PaymentId {
            paid: Some(Hash32::default())
        })
    );
    for bad in ["", "ff", &"00".repeat(33), &"zz".repeat(32)] {
        assert_eq!(Hash32::from_text(bad), None);
    }
}

#[test]
fn outpoints_are_fixed_width_and_sort_like_explorer_cursors() {
    let mut keys = Vec::new();
    for n in [0, 1, 128, 255] {
        for vout in [0, 1, 255, 256, u32::MAX] {
            let key = OutputId {
                txid: Hash32::internal([n; 32]),
                vout,
            };
            let cursor = format!("{}:{vout:08x}", key.txid);
            assert_eq!(psio::to_json(&key), format!(r#""{cursor}""#));
            assert_eq!(OutputId::from_text(&cursor), Some(key));
            assert_eq!(psio::to_pssz(&key).len(), 36);
            keys.push((psio::to_key(&key), cursor));
        }
    }
    assert!(keys
        .windows(2)
        .all(|pair| pair[0].0 < pair[1].0 && pair[0].1 < pair[1].1));
}

#[test]
fn a_script_is_a_borrowed_slice_inside_the_stored_payment() {
    use btcbridge_core::{Payment, PaymentPsszAccessors};
    let script = ScriptBytes {
        program: vec![0x51, 0x20, 0xba, 0xdf],
    };
    assert_eq!(psio::to_json(&script), r#""5120badf""#);
    let payment = Payment {
        id: 555,
        amount: 500_000,
        max_fee: 4000,
        script,
    };
    let bytes = psio::to_pssz(&payment);
    let view = PsszView::<Payment>::new_strict(&bytes).unwrap();
    let program = view.script().bytes();
    assert_eq!(program, psio::to_pssz(&payment.script));
    let buffer = bytes.as_ptr_range();
    assert!(buffer.start <= program.as_ptr() && program.as_ptr_range().end <= buffer.end);
    assert!(PsszView::<Payment>::new_strict(&bytes[..3]).is_err());
}
