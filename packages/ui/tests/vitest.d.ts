import type { AxeMatchers } from "vitest-axe";

declare module "vitest" {
  // eslint-disable-next-line @typescript-eslint/no-explicit-any
  interface Assertion<T = any> extends AxeMatchers {
    /** Vitest typings need the generic to stay compatible with `vitest-axe`. */
    readonly _axeBrand?: T;
  }
}
