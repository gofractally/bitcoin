import f0 from "./fixtures/bridge.answer.bin?bytes";
import f1 from "./fixtures/bridge.failed.answer.bin?bytes";
import f2 from "./fixtures/bridge.not-set-up.answer.bin?bytes";
import f3 from "./fixtures/bridge.paid.answer.bin?bytes";
import f4 from "./fixtures/bridge.request.bin?bytes";
import f5 from "./fixtures/bridge.signed.answer.bin?bytes";
import f6 from "./fixtures/credited.answer.bin?bytes";
import f7 from "./fixtures/credited.request.bin?bytes";
import f8 from "./fixtures/payout.answer.bin?bytes";
import f9 from "./fixtures/payout.request.bin?bytes";
import f10 from "./fixtures/payout.waiting.answer.bin?bytes";
import f11 from "./fixtures/relay.answer.bin?bytes";
import f12 from "./fixtures/relay.failed.answer.bin?bytes";
import f13 from "./fixtures/relay.request.bin?bytes";
import f14 from "./fixtures/relay.waiting.answer.bin?bytes";

const files: Record<string, Uint8Array> = {
    "bridge.answer": f0,
    "bridge.failed.answer": f1,
    "bridge.not-set-up.answer": f2,
    "bridge.paid.answer": f3,
    "bridge.request": f4,
    "bridge.signed.answer": f5,
    "credited.answer": f6,
    "credited.request": f7,
    "payout.answer": f8,
    "payout.request": f9,
    "payout.waiting.answer": f10,
    "relay.answer": f11,
    "relay.failed.answer": f12,
    "relay.request": f13,
    "relay.waiting.answer": f14,
};

export function fixture(name: string) {
    if (!Object.hasOwn(files, name)) throw Error("Missing fixture " + name);
    return new Uint8Array(files[name]);
}
export const hex = (bytes: Uint8Array) => Array.from(bytes, x => x.toString(16).padStart(2, "0")).join("");
