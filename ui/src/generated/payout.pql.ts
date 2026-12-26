// Generated from a prepared pql query (pql-prepare). Do not edit.

import { pqlQuery, type PqlTypedQuery } from "psio/pql-runtime";

/** The variables of the query: what `request` takes. */
export interface PayoutVariables {
  /** `$batch: Int!` */
  batch: number;
}

/** The data of the answer: what `read` gives as `data`. */
export interface PayoutData {
  /**
   * The Bitcoin transaction of the bridge's batch `batch` as it is
   * now, whole (hex), once two of the three signers have signed it:
   * what anybody may send to Bitcoin, and what pays every withdrawal
   * in the batch. Null until then, and for no batch. Anybody's to
   * see: it is public on Bitcoin once sent. Read when a view selects
   * it, and again when the bridge says the batch was signed or its
   * fee raised (to the accounts the batch pays).
   */
  payout: string | null;
}

/** The prepared query as `pqlQuery` takes it (for a page that reads scalars of its own: `pqlQuery(payoutArtifact, { scalars })`). */
export const payoutArtifact =
  "cHFsYQEQAAAAcAEAAQIAAAAFIACDAQAAAFOqtmSUocifwAAAAHsiayI6WyJwYXlvdXQiXSwidSI6WzBdLCJwIjpbMiwzXSwidiI6W1siYmF0Y2giLDEsNCw0XV0sIm4iOlt7ImsiOiJyIiwidyI6NCwibSI6W1sicGF5b3V0IiwxLC0xLDFdXSwiaCI6MX0seyJrIjoibyIsInQiOjJ9LHsiayI6Im8iLCJ0IjozLCJ6IjoxfSx7ImsiOiJzIn0seyJrIjoiaSIsInMiOjR9XSwiZCI6MCwiaCI6NjA2NDAzMTkxfQ==";

/**
 * The query, prepared:
 *
 *     query($batch: Int!) {
 *       payout(batch: $batch)
 *     }
 */
export const payoutQuery: PqlTypedQuery<PayoutVariables, PayoutData> = /* @__PURE__ */ pqlQuery(payoutArtifact);
