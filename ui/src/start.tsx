// Called only when the current window may host this app.
import { QueryClientProvider } from "../vendor/tanstack--react-query.mjs";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { RouterProvider } from "../vendor/react-router-dom.mjs";

import { ThemeProvider } from "../shared/components/theme-provider";
import { queryClient } from "../shared/lib/query-client";
import { Toaster } from "../shared/shadcn/ui/sonner";
import "../shared/styles/globals.css";

import { WalletSignIn } from "./components/gate";
import { isInlineDocument } from "./launch";
import { createRouter } from "./router";
import "./styles.css";

/** Draws the page into its element. */
export const start = () =>
    createRoot(document.getElementById("root")!).render(
        <StrictMode>
            <ThemeProvider defaultTheme="dark" storageKey="vite-ui-theme">
                <QueryClientProvider client={queryClient}>
                    {isInlineDocument(window.location) ? (
                        <main><WalletSignIn needsHome /></main>
                    ) : (
                        <RouterProvider router={createRouter()} />
                    )}
                    <Toaster />
                </QueryClientProvider>
            </ThemeProvider>
        </StrictMode>,
    );
