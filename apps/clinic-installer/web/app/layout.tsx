import type { Metadata } from "next";
import type { ReactNode } from "react";
import { fa } from "@clinic/ui/i18n/fa";
import "@clinic/ui/styles/index.css";

export const metadata: Metadata = { title: fa.installer };

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="fa" dir="rtl">
      <body>{children}</body>
    </html>
  );
}
