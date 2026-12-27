import { describe, expect, it } from "vitest";
import en from "./locales/en.json";
import zhCN from "./locales/zh-CN.json";

function flatten(value: Record<string, unknown>, prefix = ""): Record<string, unknown> {
  const result: Record<string, unknown> = {};
  for (const [key, item] of Object.entries(value)) {
    const fullKey = prefix ? `${prefix}.${key}` : key;
    if (item && typeof item === "object" && !Array.isArray(item)) {
      Object.assign(result, flatten(item as Record<string, unknown>, fullKey));
    } else {
      result[fullKey] = item;
    }
  }
  return result;
}

describe("bilingual localization resources", () => {
  it("keeps identical keys between en and zh-CN", () => {
    expect(Object.keys(flatten(en)).sort()).toEqual(Object.keys(flatten(zhCN)).sort());
  });

  it("has non-empty string values in both languages", () => {
    for (const resource of [flatten(en), flatten(zhCN)]) {
      for (const [key, value] of Object.entries(resource)) {
        expect(typeof value, key).toBe("string");
        expect((value as string).trim().length, key).toBeGreaterThan(0);
      }
    }
  });
});
