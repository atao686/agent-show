import "@testing-library/jest-dom/vitest";
import { cleanup } from "@testing-library/react";
import { afterEach, beforeEach } from "vitest";

beforeEach(() => {
  Object.defineProperty(navigator, "language", {
    configurable: true,
    value: "zh-CN",
  });
});

afterEach(() => {
  cleanup();
  localStorage.clear();
});
