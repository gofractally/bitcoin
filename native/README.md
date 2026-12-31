# Native regtest wallets and bridge

This review branch adds Dogecoin, Litecoin and Bitcoin Cash alongside the Bitcoin wallet. The additions use its committed HDKey, ECDSA, transaction and QR libraries. The existing BTC / BDK wallet, Home launch guard, BTC services and keys are unchanged. The executable host in this review is [Pit](https://github.com/gofractally/exchange/tree/codex/pit-markets/pit). The installed Bitcoin app does not yet expose these pages in Home.

## Run and inspect

Start the [three full-node regtests](https://github.com/gofractally/btc-relay/tree/codex/native-relays/native) and Pit using the instructions there. Select [DOGE](http://127.0.0.1:4180/#wallet/doge), [LTC](http://127.0.0.1:4180/#wallet/ltc) or [BCH](http://127.0.0.1:4180/#wallet/bch). Each wallet has six receive addresses, QR, send, maximum send, change, network fees, current outputs, transaction details, confirmations, a relay view, encrypted backup and restore. The bridge can move funds in and out independently of trading. The wallet signs sends and deposits locally. Changing the wallet seed replaces the visible key set, while bridge credit stays with the test account.

```sh
# RELAY is the native/ directory of btc-relay. PIT is the pit/ directory of exchange.
# PIT_COINS points to the three pinned daemon binaries. Build PIT/engines/pit-proof first.
node --test native/native.test.mjs
```

The integration case runs with all three environment variables set. It sends between accounts, credits a proof once, withdraws the whole balance, then tests delayed recovery and direct settlement with zero bridge credit. The browser suite lives in Pit.

## Code boundaries

- `screen.mjs` exports `showWallet`. A host supplies the signed-in session, selected network, links and a structured request function. The screen never receives a daemon RPC handle. The host in Pit uses the same per-tab signing identity for wallet commands.
- `wallet.mjs` constructs P2PKH transactions, selects inputs, signs with the Bitcoin app’s libraries and checks delayed returns. The network-specific path is `m/44'/1'/index'/0/i`. This sandbox uses indices 3, 2 and 145 for DOGE, LTC and BCH. It uses a random test seed per network and tab, with no access to real account keys. BCH uses the fork-ID signature mode. Address display is derived by the selected node. Cross-network test address strings may look alike.
- `bridge.mjs` processes confirmed non-coinbase transactions from the isolated full node. It verifies selected-chain evidence through the host's Rust Bitcoin bridge helper. The bridge uses local daemon custody for test deposits and withdrawals. This adapter has no threshold custody, persistent accounting or live service installation. A selected-chain change pauses the local index for reconciliation.
- Direct Pit trades spend one confirmed wallet output. A signed return spends it back to its owner after six blocks. The wallet sends that return and the planned payment ID over the authenticated peer link. The signed payment stays in the seller's tab until the specified PSI lock appears. Only a confirmed spend of that output can settle it. A timed return costs the seller the network fee. No bridge deposit is required.

## Limits before deployment

The test key is in session storage while the tab is open. Only the exported backup is password encrypted. Never use a real seed, address or funds. Closing a tab without its backup can lose access to the test wallet. A backup cannot recover a discarded regtest chain. Production needs the Bitcoin app's Supervisor and Vault, hardware or organizational signing policies, address discovery and synchronization, reliable transaction recovery, depth and fee policies, service schemas and independent review. The existing BTC wallet’s full script coverage and the installed bridge's validator set are outside this prototype.
