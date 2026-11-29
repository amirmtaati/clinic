import "@testing-library/jest-dom/vitest";
import * as axeMatchers from "vitest-axe/matchers";
import { afterEach, beforeEach, expect } from "vitest";
import { cleanup } from "@testing-library/react";
import { installMatchMedia, resetPrefersDark } from "./match-media";

expect.extend(axeMatchers);

beforeEach(() => {
  installMatchMedia();
  resetPrefersDark();
  document.documentElement.className = "";
});

afterEach(() => {
  cleanup();
  document.documentElement.className = "";
});
