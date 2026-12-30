# Bitcoin service API

The authoritative interface is the schema embedded in the compiled service. The SDK checks the action annotations against that schema and binds the documentation to the exact schema bytes by SHA-256.

| Service | Action reference | Generated files under `schema/` |
| --- | --- | --- |
| @btc | [btc.rs](btc.rs) | `btc.json` and `btc.docs.json` |
| @btc+1 | [btc-rpc.rs](btc-rpc.rs) | `btc-rpc.json` and `btc-rpc.docs.json` |

## Custody records

`btc::init` takes a typed `policy` record. Specify every field, including `report_blocks` (normally 1,000). The configuration and each revision carry the PSSZ policy. A revision also carries the typed plan. Its 32-byte policy identifier is SHA-256 of the policy's PSSZ bytes, including the reporting window.

`policy.xpubs` holds exactly three BIP32 public roots in signing-provider order. Each is the 78-byte payload, including its network version but excluding the Base58Check checksum. All three must match the configured network and have different public keys. Text clients still see standard `xpub` or `tpub` strings. The signing provider publishes each key once as text and the bridge compares the stored binary keys when initializing.

Use a fresh deployment. The old string arguments, rows and policy identifiers are incompatible. The public explorer keeps its HTTP response format, with text encoding at the response boundary only.

## Bitcoin byte order

`relayHeaders` takes up to 32 linked 80-byte headers. For `deposit`, `complete` and `reportSpend`, use transaction bytes (maximum 400,000) and 32-byte block and Merkle hashes in Bitcoin wire order. A branch holds up to 32 siblings from leaf to root. Reverse a displayed hash once when converting it to wire order. Header and transaction bytes themselves stay in wire order.

The bridge indexes transaction IDs by their 32 bytes in **display order** to preserve deterministic input selection and explorer cursor order. A stored output key combines this ID with a 32-bit output index. The HTTP explorer still prints lowercase transaction IDs. Its `/header` response includes the displayed parent ID extracted from header bytes 4 through 35.

## Queries

* [btcbridge-query](../rust/btcbridge-query/query.graphql)

The client prepares operations against the PQL schema at `/pql-schema` and sends the encoded query to `/pql`. The GraphQL text documents the fields. Use PsiDE’s Dependencies view to compare imported interfaces before an upgrade.

The [wire types](../rust/btcbridge/src/wire.rs) have three scalar projections. The compiled [prepared queries](../rust/bitcoin-client-plugin/src/queries.rs) bind those types directly.

| Field | PQL value | Display form |
| --- | --- | --- |
| `credited(outpoints:)` | Up to 32 `CreditPoint` records, each a display-order transaction ID and a 32-bit index | `txid:decimal-index` |
| `mine.withdrawals.txid` | `PlannedTx` with an optional display-order transaction ID | 64 hex digits, or the empty string |
| `payout` | Optional `PayoutBytes` with a signed transaction | Hexadecimal transaction, absent before signing |

## Changing the interface

Update the Rust implementation and the matching action annotations. Document who may call each action, each argument and the result. Regenerate affected client queries and update their tests. Check service schemas and imported dependencies before publishing a new revision.
