# Bitcoin browser checks

Open Tests in PsiDE to discover and run the cases in `tests/web.ts`. 101 checks exercise the Home launch guard, bridge, relay, addresses, amounts, key adapter and wallet behavior. The wallet tests run the BDK module with public test keys against a memory-only Esplora substitute. Its simulated HTTP responses complete as separate browser tasks so concurrent requests overlap. No wallet or external chain is contacted.

The UI and its tests check against PsiDE’s strict TypeScript environment. The plugin’s binary schema and SDL under `rust/bitcoin-client-api` are the source of the prepared queries committed in `ui/src/generated`. After changing a schema or query, regenerate them with `node tools/queries.mjs`. 
Set `PSIDE_SDK` to the matching SDK directory. From the repository root, verify the checked-in files and typecheck the project.

```sh
node tools/queries.mjs --check
node tools/check.mjs
```

## Refreshing browser dependencies

PsiDE uses committed ES modules and declarations, so running the app or tests requires no npm install. After updating package versions or imports, regenerate the modules and notices in a maintenance checkout.

```sh
cd tools/ui
npm ci --ignore-scripts
node prepare.mjs
node prepare.mjs --check
```

The refresh also rebuilds shared CSS, copies vendor type declarations and checks that the installed BDK package matches the expected WebAssembly digest. The browser requests `/bitcoindevkit_bg.wasm` when opening a wallet. The SDK provides the executable at build time. Review the digest and release together when upgrading BDK.
