import * as J from 'date-fns-jalali';
import { faIR } from 'date-fns-jalali/locale';
const d = new Date(2024, 1, 20); // 2024-02-20 => 1402-12-01
console.log('format PPPP:', J.format(d, 'PPPP', { locale: faIR }));
console.log('format LLLL y:', J.format(d, 'LLLL y', { locale: faIR }));
console.log('getDay Tue:', J.getDay(d));
console.log('endOfMonth day:', J.format(J.endOfMonth(d), 'd'));
console.log('startOfWeek(weekStartsOn 6):', J.format(J.startOfWeek(d, { weekStartsOn: 6 }), 'yyyy-MM-dd'));
console.log('startOfWeek(weekStartsOn 0):', J.format(J.startOfWeek(d, { weekStartsOn: 0 }), 'yyyy-MM-dd'));
// Esfand 1403 = 2025-02-20 .. 2025-03-20
const esf = new Date(2025, 2, 1);
console.log('esf format:', J.format(esf, 'LLLL y', { locale: faIR }));
console.log('esf endOfMonth:', J.format(J.endOfMonth(esf), 'yyyy/MM/dd'));
console.log('faIR code:', faIR.code, 'weekStartsOn:', faIR.options?.weekStartsOn);
console.log('exports count:', Object.keys(J).length);
console.log('has eachMonthOfInterval:', typeof J.eachMonthOfInterval, 'isSameMonth:', typeof J.isSameMonth, 'max:', typeof J.max);
