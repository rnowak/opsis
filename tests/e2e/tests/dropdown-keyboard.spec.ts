import { test, expect, gotoReady, testId } from "./fixtures";

test.describe("Dropdown keyboard navigation", () => {
  test.beforeEach(async ({ page }) => {
    await gotoReady(page, "/test/dropdown-keyboard");
    await testId(page, "kb-trigger").click();
    await expect(testId(page, "kb-first")).toBeFocused();
  });

  test("arrows skip closed submenu items and include radio items", async ({ page }) => {
    await page.keyboard.press("ArrowDown");
    await expect(testId(page, "kb-sub-trigger")).toBeFocused();
    await page.keyboard.press("ArrowDown");
    await expect(testId(page, "kb-radio-one")).toBeFocused();
    await page.keyboard.press("End");
    await expect(testId(page, "kb-radio-two")).toBeFocused();
  });

  test("ArrowRight enters the submenu, ArrowLeft returns, parent keeps its focus model", async ({ page }) => {
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("ArrowRight");
    await expect(testId(page, "kb-sub-a")).toBeFocused();
    await page.keyboard.press("ArrowDown");
    await expect(testId(page, "kb-sub-b")).toBeFocused();
    await page.keyboard.press("ArrowLeft");
    await expect(testId(page, "kb-sub-trigger")).toBeFocused();
  });

  test("typeahead matches Unicode text", async ({ page }) => {
    await page.evaluate(() => document.activeElement!.dispatchEvent(new KeyboardEvent("keydown", { key: "å", bubbles: true })));
    await expect(testId(page, "kb-radio-one")).toBeFocused();
  });

  test("Tab closes the menu", async ({ page }) => {
    await page.keyboard.press("Tab");
    await expect(testId(page, "kb-trigger")).toHaveAttribute("aria-expanded", "false");
  });
});

test("keys typed in an outside input are not intercepted by an open menu", async ({ page }) => {
  await gotoReady(page, "/test/dropdown-keyboard");
  await testId(page, "kb-trigger").click();
  await testId(page, "outside-input").focus();
  await page.keyboard.type("hi ");
  await expect(testId(page, "outside-input")).toHaveValue("hi ");
});
