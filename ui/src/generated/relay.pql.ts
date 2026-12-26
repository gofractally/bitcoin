// Generated from a prepared pql query (pql-prepare). Do not edit.

import { pqlQuery, type PqlTypedQuery } from "psio/pql-runtime";

/** The variables of the query: what `request` takes. */
export type RelayVariables = Record<string, never>;

/** The data of the answer: what `read` gives as `data`. */
export interface RelayData {
  /**
   * The Bitcoin relay the bridge reads, as the relay's own app says
   * it: the network it follows, its newest block, the confirmations a
   * proof needs, its trusted block (the first a proof may name),
   * whether it is stopped, and the newest blocks it has (at most 100,
   * newest first), each with whether a proof may name it yet.
   * Anybody's to see. Null until the relay's app has answered, and
   * where the bridge or the relay is not set up; this field's failure
   * when the relay's app stopped answering. Answered again as the
   * relay takes each Bitcoin block (the relay's app's live answer; no
   * read).
   */
  relay: {
    /**
     * The relay's app is told each block as the relay takes it. False:
     * this is as of when the relay's app last read it.
     */
    current: boolean;
    /** The Bitcoin network it follows: `bitcoin`, `signet` or `regtest`. */
    network: string;
    /**
     * The newest block of the chain the relay selected (the one with
     * the most work from its trusted block), and that block's own time
     * (seconds since 1970).
     */
    height: number;
    time: number;
    /** The confirmations a block needs before a proof in it counts. */
    required: number;
    /**
     * The relay's trusted block: the first block a proof may name. The
     * relay keeps every header from it on.
     */
    first: number;
    /** The relay is stopped: no header is taken and no proof counts. */
    paused: boolean;
    /** Why it stopped, in the relay's words; empty while it runs. */
    reason: string;
    /** The newest blocks of that chain, newest first: at most 100. */
    blocks: {
      height: number;
      /** The block's hash as Bitcoin shows it. */
      id: string;
      /** The block's own time, as its header says it (seconds since 1970). */
      time: number;
      /** How deep it is: 1 for the newest block. */
      confirmations: number;
      /**
       * A proof may name it: it is the relay's trusted block or after
       * it, and it has the confirmations a proof needs.
       */
      provable: boolean;
    }[];
  } | null;
}

/** The prepared query as `pqlQuery` takes it (for a page that reads scalars of its own: `pqlQuery(relayArtifact, { scalars })`). */
export const relayArtifact =
  "cHFsYQEqAAAAcAEAABEAAAADEA8AAAABAAIAAwAEAAUABgAHAAgQBQAAAAEAAgADAAQAq4uRNBECtgzsAgAAeyJrIjpbInJlbGF5IiwiY3VycmVudCIsIm5ldHdvcmsiLCJoZWlnaHQiLCJ0aW1lIiwicmVxdWlyZWQiLCJmaXJzdCIsInBhdXNlZCIsInJlYXNvbiIsImJsb2NrcyIsImhlaWdodCIsImlkIiwidGltZSIsImNvbmZpcm1hdGlvbnMiLCJwcm92YWJsZSJdLCJ1IjpbMCwyLDMsNCw1LDYsNyw4LDksMTAsMTIsMTMsMTQsMTUsMTZdLCJwIjpbMiwzLDMsNSwzLDEzLDMsMjEsMywyOCwzLDMzLDMsNDIsMyw0OCwzLDU1LDQsNSw0LDE0LDQsMjEsNCwyNCw0LDI5LDQsNDNdLCJ2IjpbXSwibiI6W3siayI6InIiLCJ3Ijo0LCJtIjpbWyJyZWxheSIsMSwtMSwxXV0sImgiOjF9LHsiayI6Im8iLCJ0IjoyLCJ6IjoxfSx7ImsiOiJvIiwidCI6M30seyJrIjoiciIsInciOjQsIm0iOltbImN1cnJlbnQiLDQsMSwwXSxbIm5ldHdvcmsiLDUsLTEsMF0sWyJoZWlnaHQiLDYsNCwwXSxbInRpbWUiLDYsNCwwXSxbInJlcXVpcmVkIiw2LDQsMF0sWyJmaXJzdCIsNiw0LDBdLFsicGF1c2VkIiw0LDEsMF0sWyJyZWFzb24iLDUsLTEsMF0sWyJibG9ja3MiLDcsLTEsMF1dLCJoIjoxfSx7ImsiOiJiIn0seyJrIjoicyJ9LHsiayI6ImkiLCJzIjo0fSx7ImsiOiJsIiwidCI6OCwidyI6NCwiZiI6LTF9LHsiayI6InIiLCJ3Ijo0LCJtIjpbWyJoZWlnaHQiLDYsNCwwXSxbImlkIiw1LC0xLDBdLFsidGltZSIsNiw0LDBdLFsiY29uZmlybWF0aW9ucyIsNiw0LDBdLFsicHJvdmFibGUiLDQsMSwwXV0sImgiOjF9XSwiZCI6MCwiaCI6NjA2NDAzMTkxfQ==";

/**
 * The query, prepared:
 *
 *     {
 *       relay {
 *         current network height time required first paused reason
 *         blocks { height id time confirmations provable }
 *       }
 *     }
 */
export const relayQuery: PqlTypedQuery<RelayVariables, RelayData> = /* @__PURE__ */ pqlQuery(relayArtifact);
