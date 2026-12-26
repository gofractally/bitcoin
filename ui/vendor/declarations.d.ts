// Only the symbols exported by these offline ESM bundles are available.
// The route declarations describe Bitcoin's use of React Router v6.
declare module "*vendor/react-router-dom.mjs" {
    import type { AnchorHTMLAttributes, ReactElement, ReactNode } from "react";

    export interface RouteObject {
        path: string;
        element: ReactNode;
        children?: RouteObject[];
    }
    export interface Router {
        navigate(path: string, options?: { replace?: boolean; state?: unknown }): Promise<void>;
        dispose(): void;
    }
    export function createBrowserRouter(routes: RouteObject[]): Router;
    export function createMemoryRouter(routes: RouteObject[], options?: { initialEntries?: string[] }): Router;
    export function RouterProvider(props: { router: Router; future?: { v7_startTransition?: boolean } }): ReactElement | null;
    export function Outlet(): ReactElement | null;
    export function NavLink(props: Omit<AnchorHTMLAttributes<HTMLAnchorElement>, "href" | "className"> & { className?: string | ((props: { isActive: boolean }) => string); to: string; end?: boolean }): ReactElement;
    export function Link(props: Omit<AnchorHTMLAttributes<HTMLAnchorElement>, "href"> & { to: string }): ReactElement;
    export function useParams(): Readonly<Record<string, string | undefined>>;
    export function useSearchParams(): [URLSearchParams, (params: URLSearchParams) => void];
    export function useMatch(path: string): { pathname: string; params: Record<string, string | undefined> } | null;
    export function useLocation(): Readonly<{ pathname: string; search: string; hash: string; state: unknown }>;
    export function useNavigate(): (path: string, options?: { replace?: boolean; state?: unknown }) => void;
}

declare module "*vendor/lucide-react.mjs" {
    import type { ComponentType, SVGProps } from "react";
    type Icon = ComponentType<SVGProps<SVGSVGElement> & { size?: string | number; absoluteStrokeWidth?: boolean }>;
    export const ArrowDownLeft: Icon;
    export const ArrowDownToLine: Icon;
    export const ArrowLeftRight: Icon;
    export const ArrowUpFromLine: Icon;
    export const ArrowUpRight: Icon;
    export const Bitcoin: Icon;
    export const Blocks: Icon;
    export const Check: Icon;
    export const CheckIcon: Icon;
    export const ChevronDownIcon: Icon;
    export const ChevronLeft: Icon;
    export const ChevronRightIcon: Icon;
    export const ChevronUpIcon: Icon;
    export const CircleAlert: Icon;
    export const CircleCheck: Icon;
    export const CircleIcon: Icon;
    export const ClipboardPaste: Icon;
    export const Clock: Icon;
    export const Copy: Icon;
    export const Download: Icon;
    export const ExternalLink: Icon;
    export const FlaskConical: Icon;
    export const Hourglass: Icon;
    export const House: Icon;
    export const Inbox: Icon;
    export const Info: Icon;
    export const KeyRound: Icon;
    export const Loader2: Icon;
    export const LockKeyhole: Icon;
    export const LogIn: Icon;
    export const LogOut: Icon;
    export const Monitor: Icon;
    export const Moon: Icon;
    export const Plus: Icon;
    export const RefreshCw: Icon;
    export const Repeat2: Icon;
    export const Settings: Icon;
    export const ShieldAlert: Icon;
    export const ShieldCheck: Icon;
    export const Sun: Icon;
    export const UserRound: Icon;
    export const Users: Icon;
    export const Wallet: Icon;
    export const Zap: Icon;

}

declare module "*vendor/tailwind-merge.mjs" {
    export function twMerge(...classes: (string | undefined | null | false)[]): string;
}
declare module "*vendor/usehooks-ts.mjs" {
    import type { Dispatch, SetStateAction } from "react";
    export function useLocalStorage<T>(key: string, initial: T | (() => T)): [T, Dispatch<SetStateAction<T>>, () => void];
}
declare module "*vendor/dicebear--collection.mjs" {
    export interface Style { create: Function }
    export const glass: Style;
    export const identicon: Style;
}
declare module "*vendor/dicebear--core.mjs" {
    export function createAvatar(style: { create: Function }, options: {
        seed: string; size: number; scale: number; backgroundColor: string[];
    }): { toDataUri(): string };
}

declare module "*vendor/qrcode-generator.mjs" {
    interface Code {
        addData(text: string, mode?: "Byte" | "Numeric" | "Alphanumeric" | "Kanji"): void;
        make(): void;
        getModuleCount(): number;
        isDark(row: number, col: number): boolean;
    }
    export default function qrcode(version: number, level: "L" | "M" | "Q" | "H"): Code;
}
