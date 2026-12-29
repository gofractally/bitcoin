# Bitcoin service API

The authoritative interface is the schema embedded in the compiled service. The SDK checks the action annotations against that schema and binds the documentation to the exact schema bytes by SHA-256.

| Service | Action reference | Generated files under `schema/` |
| --- | --- | --- |
| @btc | [btc.rs](btc.rs) | `btc.json` and `btc.docs.json` |
| @btc+1 | [btc-rpc.rs](btc-rpc.rs) | `btc-rpc.json` and `btc-rpc.docs.json` |

## Custody records

`btc::init` takes a typed `policy` record. Specify every field, including `report_blocks` (normally 1,000). The configuration and each revision carry the PSSZ policy. A revision also carries the typed plan. Its 32-byte policy identifier is SHA-256 of the policy's PSSZ bytes, including the reporting window.

Use a fresh deployment. The old string arguments, rows and policy identifiers are incompatible. The public explorer keeps its HTTP response format, with text encoding at the response boundary only.

## Queries

* [btcbridge-query](../rust/btcbridge-query/query.graphql)

The client prepares operations against the PQL schema at `/pql-schema` and sends the encoded query to `/pql`. The GraphQL text documents the fields. Use PsiDE’s Dependencies view to compare imported interfaces before an upgrade.

## Changing the interface

Update the Rust implementation and the matching action annotations. Document who may call each action, each argument and the result. Regenerate affected client queries and update their tests. Check service schemas and imported dependencies before publishing a new revision.
