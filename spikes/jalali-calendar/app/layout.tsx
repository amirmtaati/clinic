import type { ReactNode } from 'react';
import 'react-day-picker/style.css';
import './globals.css';

export const metadata = {
  title: 'تقویم جلالی — آزمایش',
  description: 'آزمون تقویم جلالی با react-day-picker',
};

export default function RootLayout({ children }: { children: ReactNode }) {
  return (
    <html lang="fa" dir="rtl">
      <body>{children}</body>
    </html>
  );
}
