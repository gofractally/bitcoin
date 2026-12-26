// The wallet opens only after reading the account's public keys. PsiDE
// bundles the JS glue into app.js and fetches the separate WASM on demand.
const wasmUrl = "/bitcoindevkit_bg.wasm";

import type { Account, AccountType } from "./accounts";
import { instantiateBdk } from "./bdk";
import { Coins } from "./coins";
import type { Network } from "./networks";
import { browserStore } from "./store";

export const openCoins = async (
    network: Network,
    accounts: Record<AccountType, Account>,
): Promise<Coins> =>
    Coins.open({
        bdk: await instantiateBdk(() => fetch(wasmUrl)),
        network,
        accounts,
        store: browserStore(),
    });
