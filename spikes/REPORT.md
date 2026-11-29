# Jalali Calendar Spike Report

## Analysis
- **react-day-picker**: Standard, highly accessible, supports `date-fns` with `date-fns-jalali` adapter. Best long-term.
- **@hassanmojab/react-modern-calendar-datepicker**: Purpose-built for Jalali, includes Persian, RTL, Saturday-first. Lower maintenance, less flexible styling.

## Recommendation
Use `react-day-picker` with `date-fns-jalali` for robust, accessible integration compatible with shadcn/ui.

## Limitations
- Sandbox environment restricted `create-next-app` initialization.
- Unable to verify static build without project setup.

## Next Steps
- Manual setup of minimal Vite project if needed to verify.
- Proceed with `react-day-picker` for M0 implementation.
