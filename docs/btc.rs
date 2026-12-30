/// @action createKeys
/// @brief Request the custody keys from the signing service before initializing the bridge. This setup runs once.
/// @param providers Three distinct signing provider accounts in custody order.
/// @auth Only the btc service account may perform this action.
/// @return The three key request identifiers.
fn createKeys() {}

/// @action init
/// @brief Initialize the bridge once after the custody providers have supplied their keys. Checks the Bitcoin network and custody policy.
/// @param policy Typed custody policy including network, three 78-byte BIP32 public roots in provider order, limits, transaction fees and reporting window.
/// @param treasury Account receiving the treasury portion of bridge fees.
/// @auth Only the btc service account may perform this action.
/// @return Token number created for the Bitcoin bridge.
fn init() {}

/// @action newAddress
/// @brief Assign a fresh Bitcoin deposit address to the sender. The bridge retains the association so another person cannot redirect a proof.
/// @auth The authenticated sender acts for their own account.
/// @return The sender’s new DepositAddress record.
fn newAddress() {}

/// @action setTestMins
/// @brief Adjust deposit and withdrawal thresholds on test networks. Mainnet rejects this action.
/// @param min_deposit Minimum deposit in satoshis.
/// @param min_withdrawal Minimum withdrawal in satoshis.
/// @auth Only the btc service account may perform this action.
/// @return No value. A failed check aborts the transaction.
fn setTestMins() {}

/// @action setReportBlocks
/// @brief Change how long after confirmation a deposit may be reported. On mainnet the window may only grow. Previously closed blocks stay closed.
/// @param report_blocks Reporting window from 288 through 52,560 Bitcoin blocks.
/// @auth Only the btc service account may perform this action.
/// @return No value. A failed check aborts the transaction.
fn setReportBlocks() {}

/// @action setDepFees
/// @brief Schedule new deposit fees one day in advance. The publisher receives a percentage of the fee, not an additional charge.
/// @param fee_bps Deposit fee from 0 through 100 basis points.
/// @param publisher_bps Publisher share of the fee from 0 through 10,000 basis points.
/// @auth Only the btc service account may perform this action.
/// @return No value. A failed check aborts the transaction.
fn setDepFees() {}

/// @action relayHeaders
/// @brief Forward headers to the Bitcoin relay. This may precede a proof in the same transaction.
/// @param headers One to 32 linked headers in chain order, each 80 Bitcoin wire bytes. Use the relay’s signetHeaders for Signet.
/// @auth Any sender may advance the bridge subject to the current bridge and relay checks.
/// @return No value. A failed check aborts the transaction.
fn relayHeaders() {}

/// @action deposit
/// @brief Prove a deposit within the reporting window. Credit the bound address owner after fees. Reusing a credited output is rejected.
/// @param raw Serialized Bitcoin transaction, at most 400,000 wire bytes.
/// @param block Confirmed block hash, 32 bytes in Bitcoin wire order.
/// @param siblings Up to 32 Merkle siblings from leaf to root, each 32 bytes in Bitcoin wire order.
/// @param position Zero-based transaction position within the block.
/// @param vout Zero-based output index of the deposit in the proven transaction.
/// @auth Any sender may publish a valid proof. The service verifies it before changing state.
/// @return No value. A failed check aborts the transaction.
fn deposit() {}

/// @action withdraw
/// @brief Queue a Bitcoin payment and reserve the sender’s balance for the payment and fee.
/// @param address Bitcoin destination address for the configured network.
/// @param amount Payment size in satoshis.
/// @param max_fee Maximum fee the owner accepts in satoshis.
/// @auth The authenticated sender acts for their own account.
/// @return The withdrawal request number.
fn withdraw() {}

/// @action makeBatch
/// @brief Build the next eligible withdrawal batch against the available custody outputs. The service fixes the payments and inputs.
/// @auth Any sender may advance the bridge subject to the current bridge and relay checks.
/// @return The new batch number.
fn makeBatch() {}

/// @action bump
/// @brief Request a higher-fee revision of an outstanding batch after the five-minute replacement delay.
/// @param batch Identifier of the withdrawal batch.
/// @param fee_rate Replacement fee rate above the current rate and at most the configured maximum.
/// @auth Any sender may advance the bridge subject to the current bridge and relay checks.
/// @return No value. A failed check aborts the transaction.
fn bump() {}

/// @action requestSigs
/// @brief Open signing requests for inputs of the current uncompleted revision. Each call limits its own work.
/// @param batch Identifier of the withdrawal batch.
/// @param rev Revision number within this batch.
/// @param signer Index of one signing provider, from 0 through 2.
/// @param max_requests Maximum number of signing requests to open, from 1 through 16.
/// @auth Any sender may advance the bridge subject to the current bridge and relay checks.
/// @return No value. A failed check aborts the transaction.
fn requestSigs() {}

/// @action gather
/// @brief Collect a provider’s available input signatures. Once two providers have signed, the completed transaction is available through findRevision.
/// @param batch Identifier of the withdrawal batch.
/// @param rev Revision number within this batch.
/// @param signer Index of one signing provider, from 0 through 2.
/// @auth Any sender may advance the bridge subject to the current bridge and relay checks.
/// @return No value. A failed check aborts the transaction.
fn gather() {}

/// @action complete
/// @brief Prove confirmation of an authorized batch transaction and settle its requests against the custody outputs.
/// @param raw Serialized Bitcoin transaction, at most 400,000 wire bytes.
/// @param block Confirmed block hash, 32 bytes in Bitcoin wire order.
/// @param siblings Up to 32 Merkle siblings from leaf to root, each 32 bytes in Bitcoin wire order.
/// @param position Zero-based transaction position within the block.
/// @auth Any sender may publish a valid proof. The service verifies it before changing state.
/// @return No value. A failed check aborts the transaction.
fn complete() {}

/// @action reportSpend
/// @brief Pause the bridge upon proof of an unexpected transaction spending a tracked output. Authorized transactions must be settled with complete.
/// @param raw Serialized Bitcoin transaction, at most 400,000 wire bytes.
/// @param block Confirmed block hash, 32 bytes in Bitcoin wire order.
/// @param siblings Up to 32 Merkle siblings from leaf to root, each 32 bytes in Bitcoin wire order.
/// @param position Zero-based transaction position within the block.
/// @auth Any sender may publish a valid proof. The service verifies it before changing state.
/// @return No value. A failed check aborts the transaction.
fn reportSpend() {}

/// @action findRevision
/// @brief Look up an exact batch revision for inspection or broadcasting.
/// @param batch Identifier of the withdrawal batch.
/// @param rev Revision number within this batch.
/// @auth Public read. No account-specific authority is required.
/// @return The revision and its plan, with raw transaction bytes when ready, or no value when absent.
fn findRevision() {}

/// @action cancel
/// @brief Cancel a withdrawal that has not been committed to a batch and return the reserved balance.
/// @param request Number of the withdrawal request.
/// @auth Only the withdrawal owner may cancel it.
/// @return No value. A failed check aborts the transaction.
fn cancel() {}

/// @action clean
/// @brief Prune expired deposit history, finished withdrawals and settled batches after the 548-day retention period. Pending requests remain intact.
/// @param n Requested removal limit, capped at 64 per call.
/// @auth Any sender may request cleanup.
/// @return The number of records removed.
fn clean() {}

/// @action getState
/// @brief Read bridge configuration and status.
/// @auth Public read. No account-specific authority is required.
/// @return The Config record. Calling before initialization aborts.
fn getState() {}

/// @action heldFor
/// @brief Read the amount held by the bridge for one account.
/// @param account Account whose available balance is requested.
/// @auth Only the bridge query service btc+1 may request this balance.
/// @return Amount held in local token units.
fn heldFor() {}
