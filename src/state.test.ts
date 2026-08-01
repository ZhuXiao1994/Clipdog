import { describe, expect, it } from "vitest";
import { filterEntries } from "./state";

describe("clipboard list filtering", () => {
  it("matches content case-insensitively and preserves order", () => {
    const result = filterEntries(
      [{ content: "Deploy API" }, { content: "Readme" }, { content: "API token" }],
      "api",
    );
    expect(result.map((entry) => entry.content)).toEqual(["Deploy API", "API token"]);
  });
});
