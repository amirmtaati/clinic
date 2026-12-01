# docs/GLOSSARY_FA.md — Persian Terminology Glossary

This glossary is the authoritative source for all Persian UI terminology.
Every new concept introduced in code must be added here first.
Mark uncertain wording `REVIEW-FA`.

## Core Domain Terms

| English | Persian | Notes |
|---------|---------|-------|
| Patient | بیمار | |
| Visit / Appointment | نوبت | |
| Service / Procedure | خدمت | Billable procedure |
| Bill / Invoice | صورت‌حساب | |
| Payment | پرداخت | |
| Receipt | رسید | Printed payment confirmation |
| Inventory Item | کالا | Physical stock item |
| Insurance | بیمه | |
| Insurance Provider | شرکت بیمه | |
| Expense | هزینه | |
| Receivable | مطالبات | Outstanding unpaid bills |
| Stock / Inventory | موجودی | |
| Stock Movement | گردش موجودی | Ledger entry |
| Purchase | خرید | Stock addition |
| Consumption | مصرف | Stock deduction linked to visit |
| Adjustment | تعدیل | Manual stock correction |
| Waste / Expired | ضایعات | Stock loss |
| Category | دسته‌بندی | |
| Supplier | تأمین‌کننده | |
| Unit | واحد | e.g. عدد، میلی‌لیتر، گرم |

## Billing & Finance

| English | Persian | Notes |
|---------|---------|-------|
| Billed Revenue | درآمد صورت‌حساب‌شده | |
| Collected Revenue | درآمد وصول‌شده | |
| Outstanding Balance | مانده بدهی | |
| Discount | تخفیف | |
| Insurance Share | سهم بیمه | |
| Total Due | مبلغ قابل پرداخت | |
| Net Profit | سود خالص | |
| Cost of Goods | بهای تمام‌شده کالا | COGS |
| Operating Expenses | هزینه‌های عملیاتی | |
| Cash Basis | مبنای نقدی | Accounting method used in v1 |
| Payment Method | روش پرداخت | |
| Cash | نقد | |
| Card | کارت | |
| Bank Transfer | انتقال بانکی | |
| Cheque | چک | |
| Void / Cancel Bill | ابطال صورت‌حساب | |
| Adjustment Entry | سند تعدیل | |
| Audit Log | گزارش تغییرات | |

## Visit & Clinical

| English | Persian | Notes |
|---------|---------|-------|
| Scheduled | برنامه‌ریزی‌شده | Visit status |
| Checked In | حضور یافته | Visit status |
| In Progress | در حال انجام | Visit status |
| Completed | انجام‌شده | Visit status |
| Cancelled | لغو‌شده | Visit status |
| No Show | غیبت | Visit status |
| Reschedule | تغییر وقت | |
| Conflict | تداخل وقت | Overlapping visits |
| Duration | مدت زمان | |
| Notes | یادداشت | |
| Consultation | مشاوره | Visit type |

## Patients

| English | Persian | Notes |
|---------|---------|-------|
| Patient ID | شناسه بیمار | e.g. A17 |
| National ID / Code Melli | کد ملی | 10-digit Iranian ID |
| First Name | نام | |
| Last Name | نام خانوادگی | |
| Phone | شماره تلفن | |
| Birth Date | تاریخ تولد | |
| Archive | بایگانی | Soft-delete |
| Active | فعال | |
| Archived | بایگانی‌شده | |

## App Shell & Settings

| English | Persian | Notes |
|---------|---------|-------|
| Dashboard | داشبورد | |
| Dashboard Layout | چیدمان داشبورد | Widget visibility and ordering |
| Patients | بیماران | Nav item |
| Visits | نوبت‌ها | Nav item |
| Services | خدمات | Nav item |
| Inventory | موجودی | Nav item |
| Billing | صورت‌حساب‌ها | Nav item |
| Finance | مالی | Nav item |
| Settings | تنظیمات | Nav item |
| Search | جستجو | |
| Clinic Name | نام مطب | |
| Owner | مدیر | Role |
| Assistant | دستیار | Role |
| Theme | پوسته | Light/Dark/System |
| Appearance | ظاهر برنامه | Theme settings |
| Light | روشن | |
| Dark | تاریک | |
| System | سیستم | Follow OS setting |
| Currency | واحد پول | Toman / Rial |
| Toman | تومان | |
| Rial | ریال | |
| Working Days | روزهای کاری | |
| Non-working Day | روز غیرکاری | Calendar display preference |
| Calendar Settings | تنظیمات تقویم | Date display and working days |
| Backup | پشتیبان‌گیری | |
| Restore | بازیابی | |
| Export | خروجی | |
| License | مجوز | |
| About | درباره | |
| Dental Clinic Management | مدیریت مطب دندان‌پزشکی | Clinic App name |
| Clinic Software Setup | راه‌اندازی نرم‌افزار مطب | Installer name |
| Setup Steps | مراحل راه‌اندازی | Installer guide |
| Page Not Found | صفحه پیدا نشد | Navigation error |
| Return Home | بازگشت به صفحه اصلی | Navigation recovery |
| Unexpected Error | خطای پیش‌بینی‌نشده | App fallback |
| Try Again | تلاش دوباره | Error recovery |

## License & Lock States

| English | Persian | Notes |
|---------|---------|-------|
| Unlicensed | بدون مجوز | |
| Active | فعال | |
| Expiring Soon | به‌زودی منقضی می‌شود | |
| Grace Period | دوره اضطراری | |
| Expired | منقضی‌شده | |
| Revoked | ابطال‌شده | |
| Clock Suspect | ساعت مشکوک | REVIEW-FA |
| Tampered | دستکاری‌شده | REVIEW-FA |
| Activate | فعال‌سازی | |
| License Key | کد مجوز | |
| Read-Only Mode | حالت فقط‌خواندنی | |

## Calendar & Time

| English | Persian | Notes |
|---------|---------|-------|
| Jalali / Solar Hijri | شمسی | Calendar system |
| Gregorian | میلادی | Secondary/optional |
| Saturday | شنبه | Week start |
| Sunday | یک‌شنبه | |
| Monday | دوشنبه | |
| Tuesday | سه‌شنبه | |
| Wednesday | چهارشنبه | |
| Thursday | پنج‌شنبه | |
| Friday | جمعه | Off day |
| Today | امروز | |
| This Week | این هفته | |
| This Month | این ماه | |

## Charts & Reports

| English | Persian | Notes |
|---------|---------|-------|
| Revenue | درآمد | |
| Profit | سود | |
| Revenue Over Time | درآمد در طول زمان | |
| Expenses Breakdown | تفکیک هزینه‌ها | |
| Top Services | بهترین خدمات | |
| Receivables Aging | سن مطالبات | REVIEW-FA |
| Visits Per Period | نوبت‌ها در دوره | |
| Payment Method Mix | ترکیب روش‌های پرداخت | |
| New Patients | بیماران جدید | |
| Period Selector | انتخاب بازه زمانی | |
| Compare to Previous | مقایسه با دوره قبل | |
| Average | میانگین | |
| No-Show Rate | نرخ غیبت | |
| Low Stock Alert | هشدار کمبود موجودی | |
| Threshold | حداقل موجودی | |
| KPI | شاخص‌های کلیدی عملکرد | |
