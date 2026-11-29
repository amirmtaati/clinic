// Each class may have a variant prefix and Tailwind's negative/important modifiers.
export const PHYSICAL_DIRECTION_PATTERN =
  /(?:^|[\s:])!?-?(?:(?:ml|mr|pl|pr|left|right|scroll-ml|scroll-mr|scroll-pl|scroll-pr|border-[lr]|rounded-(?:l|r|tl|tr|bl|br)|translate-x)(?=-|!|\s|$)|(?:text|float|clear)-(?:left|right)(?=!|\s|$)|\[(?:left|right|margin-left|margin-right|padding-left|padding-right):)/u;
