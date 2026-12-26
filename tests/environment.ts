// Restore the sandbox's own property descriptors even on assertion failure.
// localStorage may be an accessor that throws in an opaque-origin frame.
const originals = new Map<string, PropertyDescriptor | undefined>();
const RealDate = Date;
export const vi = {
    stubGlobal(key: "fetch" | "localStorage", value: unknown) {
        if (!originals.has(key)) originals.set(key, Object.getOwnPropertyDescriptor(globalThis, key));
        Object.defineProperty(globalThis, key, { value, writable: true, configurable: true });
    },
    unstubAllGlobals() {
        for (const [key, original] of originals) {
            if (original) Object.defineProperty(globalThis, key, original);
            else Reflect.deleteProperty(globalThis, key);
        }
        originals.clear();
    },
    useFakeTimers({ now }: { toFake: ["Date"]; now: number }) {
        globalThis.Date = new Proxy(RealDate, {
            get(target, key) { return key === "now" ? () => now : Reflect.get(target, key); },
            construct(target, args) { return Reflect.construct(target, args.length ? args : [now]); },
            apply() { return new RealDate(now).toString(); },
        });
    },
    useRealTimers() { globalThis.Date = RealDate; },
};
