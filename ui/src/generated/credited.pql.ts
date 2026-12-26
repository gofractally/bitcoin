// Generated from a prepared pql query (pql-prepare). Do not edit.

import { pqlQuery, type PqlTypedQuery } from "psio/pql-runtime";

/** The variables of the query: what `request` takes. */
export interface CreditedVariables {
  /** `$outpoints: [String!]!` */
  outpoints: string[];
}

/** The data of the answer: what `read` gives as `data`. */
export interface CreditedData {
  /**
   * For each Bitcoin output (`<txid>:<index>`, the id as Bitcoin shows
   * it), in the order given: whether the bridge has credited it. At
   * most 32; more, or one that is no output's name, is this field's
   * failure. The bridge's outputs are public on Bitcoin; this says
   * nothing of whose they are. Answered again when a deposit to one of
   * the signed-in account's addresses is credited (the service says it
   * to the account; no read).
   */
  credited: boolean[] | null;
}

/** The prepared query as `pqlQuery` takes it (for a page that reads scalars of its own: `pqlQuery(creditedArtifact, { scalars })`). */
export const creditedArtifact =
  "cHFsYQEQAAAAcAEAAQIAAAAEIACDAQAAAPWLl8rCe8V3/AAAAHsiayI6WyJjcmVkaXRlZCJdLCJ1IjpbMF0sInAiOlsyLDNdLCJ2IjpbWyJvdXRwb2ludHMiLDEsNSwtMV1dLCJuIjpbeyJrIjoiciIsInciOjQsIm0iOltbImNyZWRpdGVkIiwxLC0xLDFdXSwiaCI6MX0seyJrIjoibyIsInQiOjJ9LHsiayI6Im8iLCJ0IjozLCJ6IjoxfSx7ImsiOiJsIiwidCI6NCwidyI6NCwiZiI6MX0seyJrIjoiYiJ9LHsiayI6ImwiLCJ0Ijo2LCJ3Ijo0LCJmIjotMX0seyJrIjoicyJ9XSwiZCI6MCwiaCI6NjA2NDAzMTkxfQ==";

/**
 * The query, prepared:
 *
 *     query($outpoints: [String!]!) {
 *       credited(outpoints: $outpoints)
 *     }
 */
export const creditedQuery: PqlTypedQuery<CreditedVariables, CreditedData> = /* @__PURE__ */ pqlQuery(creditedArtifact);
