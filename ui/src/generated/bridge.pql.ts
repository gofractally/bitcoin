// Generated from a prepared pql query (pql-prepare). Do not edit.

import { pqlQuery, type PqlTypedQuery } from "psio/pql-runtime";

/** The variables of the query: what `request` takes. */
export type BridgeVariables = Record<string, never>;

/** The data of the answer: what `read` gives as `data`. */
export interface BridgeData {
  /**
   * The account this answer is of: who is signed in where the plugin
   * runs; empty for nobody. A view that shows what is one account's
   * (`mine`) selects it with what it shows, and shows nothing of an
   * answer that names another.
   */
  user: string;
  /**
   * The bridge: whether it is set up on this network, the Bitcoin
   * network it holds bitcoin on, its token, its smallest amounts and
   * its fees, and whether it is stopped. Anybody's to see. Answered
   * again when the bridge is set up or stopped and when its own
   * account changes a figure (the service says each to everybody; no
   * read). The relay's figures in it (`required`, `relayHeight`,
   * `relayTime`, `relayPaused`) follow the relay's own word as the
   * relay takes each Bitcoin block (its plugin's live answer; no
   * read), while the relay's plugin is kept current.
   */
  bridge: {
    /** False until the bridge is set up on this network: the rest is empty. */
    ready: boolean;
    /**
     * The Bitcoin network the bridge holds bitcoin on, as the relay
     * names it: `bitcoin`, `signet` or `regtest`.
     */
    network: string;
    /**
     * The number of the bridge's token here (`btc`): one unit is one
     * satoshi.
     */
    token: number;
    /** The bridge is stopped: nothing can be moved in or out. */
    paused: boolean;
    /** Why it stopped, in the service's words; empty while it runs. */
    reason: string;
    /**
     * The confirmations a deposit or a payment needs before it counts.
     * THE RELAY'S TO SAY, as the three relay fields below are: they
     * follow the relay's own word while its plugin is kept current,
     * and are otherwise as of when the bridge was read.
     */
    required: number;
    /**
     * The newest Bitcoin block the relay has, and that block's own time
     * (seconds since 1970).
     */
    relayHeight: number;
    relayTime: number;
    /** The relay is stopped. */
    relayPaused: boolean;
    /** The smallest deposit the bridge credits, in satoshis. */
    minDeposit: bigint;
    /** The smallest withdrawal it pays, in satoshis. */
    minWithdrawal: bigint;
    /** What a withdrawal costs beside Bitcoin's own fee, in satoshis. */
    serviceFee: bigint;
    /**
     * The share of a deposit kept as its fee now, in hundredths of a
     * percent.
     */
    depositFeeBps: number;
    /**
     * A fee that was announced and does not apply yet: the share, and
     * from when (seconds since 1970). None announced: the share that
     * applies, and 0.
     */
    nextFeeBps: number;
    nextFeeAt: bigint;
  } | null;
  /**
   * What is the signed-in account's own at the bridge: what the bridge
   * holds for it (`held`, satoshis), its deposit addresses (newest
   * first) and its withdrawals that are not settled yet (newest
   * first). Nobody signed in: nothing held, no rows. Answered again
   * when the account is given a deposit address, and as a withdrawal
   * of its own is asked for, put into a batch, signed, paid or
   * cancelled, here or on another device (the service says each to
   * the account; no read); `held` follows the wallet's word on what
   * this app holds for the account, as it changes.
   */
  mine: {
    /**
     * What the bridge holds for the account, in satoshis: the account's
     * to move out, and (with the wallet) to take into its own balance.
     */
    held: bigint;
    /** Its deposit addresses, newest first (at most 50). */
    addresses: {
      /** Its number among all the bridge's deposit addresses. */
      index: number;
      address: string;
    }[];
    /** Its withdrawals that are not settled yet, newest first (at most 50). */
    withdrawals: {
      /** The request's number. */
      id: bigint;
      /** The Bitcoin address it pays. */
      address: string;
      /**
       * What is paid, the most its Bitcoin fee may be, and the bridge's
       * own fee: satoshis, all three set aside when it was asked for.
       */
      amount: bigint;
      maxFee: bigint;
      serviceFee: bigint;
      /**
       * 0: waiting for the next batch. 1: in a batch (the Bitcoin
       * transaction is fixed and being signed). 4: set aside, its fee
       * allowance is too low for now. 5: waiting until the bridge's own
       * bitcoin can pay it.
       */
      status: number;
      /** The batch it is in; 0: none yet. */
      batch: number;
      /**
       * How many of the three signers have signed that batch's
       * transaction (two are enough).
       */
      signed: number;
      /**
       * The id of the Bitcoin transaction that pays it, as Bitcoin shows
       * it, once it is in a batch (a raised fee makes it another).
       * Empty: in no batch yet. With two signatures the transaction is
       * whole (`payout`), and anybody may send it to Bitcoin.
       */
      txid: string;
      /** The signed-in account may still cancel it: it is in no batch. */
      canCancel: boolean;
    }[];
  } | null;
}

/** The prepared query as `pqlQuery` takes it (for a page that reads scalars of its own: `pqlQuery(bridgeArtifact, { scalars })`). */
export const bridgeArtifact =
  "cHFsYQFSAAAAcAEAACUAAAAAAAEQDwAAAAEAAgADAAQABQAGAAcACAAJAAoACwAMAA0ADgACEBEAAAABEAIAAAABAAIQCgAAAAEAAgADAAQABQAGAAcACAAJAK4WNU6fZKnqVQYAAHsiayI6WyJ1c2VyIiwiYnJpZGdlIiwicmVhZHkiLCJuZXR3b3JrIiwidG9rZW4iLCJwYXVzZWQiLCJyZWFzb24iLCJyZXF1aXJlZCIsInJlbGF5SGVpZ2h0IiwicmVsYXlUaW1lIiwicmVsYXlQYXVzZWQiLCJtaW5EZXBvc2l0IiwibWluV2l0aGRyYXdhbCIsInNlcnZpY2VGZWUiLCJkZXBvc2l0RmVlQnBzIiwibmV4dEZlZUJwcyIsIm5leHRGZWVBdCIsIm1pbmUiLCJoZWxkIiwiYWRkcmVzc2VzIiwiaW5kZXgiLCJhZGRyZXNzIiwid2l0aGRyYXdhbHMiLCJpZCIsImFkZHJlc3MiLCJhbW91bnQiLCJtYXhGZWUiLCJzZXJ2aWNlRmVlIiwic3RhdHVzIiwiYmF0Y2giLCJzaWduZWQiLCJ0eGlkIiwiY2FuQ2FuY2VsIl0sInUiOlswLDEsMyw0LDUsNiw3LDgsOSwxMCwxMSwxMiwxMywxNCwxNSwxNiwxNywxOCwyMCwyMSwyMywyNCwyNSwyNywyOCwyOSwzMCwzMSwzMiwzMywzNCwzNSwzNl0sInAiOlsyLDMsMywzLDQsNSw0LDExLDQsMTksNCwyNSw0LDMyLDUsNSw1LDE0LDUsMjYsNSwzNiw2LDUsNiwxNiw2LDMwLDYsNDEsNiw1NSw2LDY2LDgsMyw5LDUsMTAsNSwxMCwxNywxMCwyMywxMSw1LDExLDE5LDExLDIyLDExLDMwLDExLDM3LDExLDQ0LDExLDU1LDExLDYyLDExLDY4LDExLDc1LDExLDgwXSwidiI6W10sIm4iOlt7ImsiOiJyIiwidyI6NCwibSI6W1sidXNlciIsMSwtMSwwXSxbImJyaWRnZSIsMiwtMSwxXSxbIm1pbmUiLDgsLTEsMV1dLCJoIjoxfSx7ImsiOiJzIn0seyJrIjoibyIsInQiOjMsInoiOjF9LHsiayI6Im8iLCJ0Ijo0fSx7ImsiOiJyIiwidyI6NCwibSI6W1sicmVhZHkiLDUsMSwwXSxbIm5ldHdvcmsiLDEsLTEsMF0sWyJ0b2tlbiIsNiw0LDBdLFsicGF1c2VkIiw1LDEsMF0sWyJyZWFzb24iLDEsLTEsMF0sWyJyZXF1aXJlZCIsNiw0LDBdLFsicmVsYXlIZWlnaHQiLDYsNCwwXSxbInJlbGF5VGltZSIsNiw0LDBdLFsicmVsYXlQYXVzZWQiLDUsMSwwXSxbIm1pbkRlcG9zaXQiLDcsOCwwXSxbIm1pbldpdGhkcmF3YWwiLDcsOCwwXSxbInNlcnZpY2VGZWUiLDcsOCwwXSxbImRlcG9zaXRGZWVCcHMiLDYsNCwwXSxbIm5leHRGZWVCcHMiLDYsNCwwXSxbIm5leHRGZWVBdCIsNyw4LDBdXSwiaCI6MX0seyJrIjoiYiJ9LHsiayI6ImkiLCJzIjo0fSx7ImsiOiJpIiwicyI6OH0seyJrIjoibyIsInQiOjksInoiOjF9LHsiayI6Im8iLCJ0IjoxMH0seyJrIjoiciIsInciOjQsIm0iOltbImhlbGQiLDcsOCwwXSxbImFkZHJlc3NlcyIsMTEsLTEsMF0sWyJ3aXRoZHJhd2FscyIsMTMsLTEsMF1dLCJoIjoxfSx7ImsiOiJsIiwidCI6MTIsInciOjQsImYiOi0xfSx7ImsiOiJyIiwidyI6NCwibSI6W1siaW5kZXgiLDYsNCwwXSxbImFkZHJlc3MiLDEsLTEsMF1dLCJoIjoxfSx7ImsiOiJsIiwidCI6MTQsInciOjQsImYiOi0xfSx7ImsiOiJyIiwidyI6NCwibSI6W1siaWQiLDcsOCwwXSxbImFkZHJlc3MiLDEsLTEsMF0sWyJhbW91bnQiLDcsOCwwXSxbIm1heEZlZSIsNyw4LDBdLFsic2VydmljZUZlZSIsNyw4LDBdLFsic3RhdHVzIiwxNSwxLDBdLFsiYmF0Y2giLDYsNCwwXSxbInNpZ25lZCIsMTUsMSwwXSxbInR4aWQiLDEsLTEsMF0sWyJjYW5DYW5jZWwiLDUsMSwwXV0sImgiOjF9LHsiayI6ImkiLCJzIjoxfV0sImQiOjAsImgiOjYwNjQwMzE5MX0=";

/**
 * The query, prepared:
 *
 *     {
 *       user
 *       bridge {
 *         ready network token paused reason
 *         required relayHeight relayTime relayPaused
 *         minDeposit minWithdrawal serviceFee depositFeeBps nextFeeBps nextFeeAt
 *       }
 *       mine {
 *         held
 *         addresses { index address }
 *         withdrawals { id address amount maxFee serviceFee status batch signed txid canCancel }
 *       }
 *     }
 */
export const bridgeQuery: PqlTypedQuery<BridgeVariables, BridgeData> = /* @__PURE__ */ pqlQuery(bridgeArtifact);
