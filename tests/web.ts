import { run } from "./spec";
import "./lib/bitcoin/accounts.test.ts";
import "./lib/bitcoin/address.test.ts";
import "./lib/bitcoin/coins.test.ts";
import "./lib/bitcoin/descriptors.test.ts";
import "./lib/bitcoin/esplora.test.ts";
import "./lib/bitcoin/fees.test.ts";
import "./lib/bitcoin/format.test.ts";
import "./lib/bitcoin/tx.test.ts";
import "./lib/bridge.test.ts";
import "./lib/keys-plugin.test.ts";
import "./lib/live.test.ts";
import "./lib/proofs.test.ts";
import "./lib/relay.test.ts";
import "./main.test.ts";

await run();
