import { test, expect, gotoReady, testId } from "./fixtures";

test.describe("RadioGroup", () => {
  test.beforeEach(async ({ page }) => {
    await gotoReady(page, "/test/radio-group");
  });

  test("renders with role=radiogroup", async ({ page }) => {
    const group = testId(page, "radio-group");
    await expect(group).toHaveAttribute("role", "radiogroup");
  });

  test("items have role=radio with aria-checked", async ({ page }) => {
    const item1 = testId(page, "radio-item-1");
    const item2 = testId(page, "radio-item-2");
    await expect(item1).toHaveAttribute("role", "radio");
    await expect(item1).toHaveAttribute("aria-checked", "true");
    await expect(item2).toHaveAttribute("aria-checked", "false");
  });

  test("roving tabindex: selected item has tabindex=0, others -1", async ({ page }) => {
    const item1 = testId(page, "radio-item-1");
    const item2 = testId(page, "radio-item-2");
    const item3 = testId(page, "radio-item-3");

    await expect(item1).toHaveAttribute("tabindex", "0");
    await expect(item2).toHaveAttribute("tabindex", "-1");
    await expect(item3).toHaveAttribute("tabindex", "-1");
  });

  test("Tab from outside lands on selected item", async ({ page }) => {
    // option-1 is selected by default
    await page.keyboard.press("Tab");
    const focused = page.locator(":focus");
    await expect(focused).toHaveAttribute("data-testid", "radio-item-1");
  });

  test("ArrowDown moves selection to next item", async ({ page }) => {
    const item1 = testId(page, "radio-item-1");
    await item1.focus();

    await page.keyboard.press("ArrowDown");

    // Item 2 should now be selected and focused
    const item2 = testId(page, "radio-item-2");
    await expect(item2).toHaveAttribute("aria-checked", "true");
    await expect(item2).toBeFocused();

    // Value display updates
    await expect(testId(page, "radio-value")).toContainText("option-2");
  });

  test("ArrowRight moves selection to next item", async ({ page }) => {
    const item1 = testId(page, "radio-item-1");
    await item1.focus();

    await page.keyboard.press("ArrowRight");

    const item2 = testId(page, "radio-item-2");
    await expect(item2).toHaveAttribute("aria-checked", "true");
    await expect(item2).toBeFocused();
  });

  test("ArrowUp moves selection to previous item", async ({ page }) => {
    // Select item 2 first
    const item2 = testId(page, "radio-item-2");
    await item2.click();
    await item2.focus();

    await page.keyboard.press("ArrowUp");

    const item1 = testId(page, "radio-item-1");
    await expect(item1).toHaveAttribute("aria-checked", "true");
    await expect(item1).toBeFocused();
  });

  test("ArrowLeft moves selection to previous item", async ({ page }) => {
    const item2 = testId(page, "radio-item-2");
    await item2.click();
    await item2.focus();

    await page.keyboard.press("ArrowLeft");

    const item1 = testId(page, "radio-item-1");
    await expect(item1).toHaveAttribute("aria-checked", "true");
    await expect(item1).toBeFocused();
  });

  test("ArrowDown wraps from last to first", async ({ page }) => {
    const item3 = testId(page, "radio-item-3");
    await item3.click();
    await item3.focus();

    await page.keyboard.press("ArrowDown");

    const item1 = testId(page, "radio-item-1");
    await expect(item1).toHaveAttribute("aria-checked", "true");
    await expect(item1).toBeFocused();
  });

  test("ArrowUp wraps from first to last", async ({ page }) => {
    const item1 = testId(page, "radio-item-1");
    await item1.focus();

    await page.keyboard.press("ArrowUp");

    const item3 = testId(page, "radio-item-3");
    await expect(item3).toHaveAttribute("aria-checked", "true");
    await expect(item3).toBeFocused();
  });

  test("Home selects first item", async ({ page }) => {
    const item3 = testId(page, "radio-item-3");
    await item3.click();
    await item3.focus();

    await page.keyboard.press("Home");

    const item1 = testId(page, "radio-item-1");
    await expect(item1).toHaveAttribute("aria-checked", "true");
    await expect(item1).toBeFocused();
  });

  test("End selects last item", async ({ page }) => {
    const item1 = testId(page, "radio-item-1");
    await item1.focus();

    await page.keyboard.press("End");

    const item3 = testId(page, "radio-item-3");
    await expect(item3).toHaveAttribute("aria-checked", "true");
    await expect(item3).toBeFocused();
  });

  test("tabindex updates after keyboard navigation", async ({ page }) => {
    const item1 = testId(page, "radio-item-1");
    const item2 = testId(page, "radio-item-2");
    await item1.focus();

    await page.keyboard.press("ArrowDown");

    // Now item 2 should have tabindex=0, item 1 should have -1
    await expect(item2).toHaveAttribute("tabindex", "0");
    await expect(item1).toHaveAttribute("tabindex", "-1");
  });

  test("click selects item", async ({ page }) => {
    const item2 = testId(page, "radio-item-2");
    await item2.click();

    await expect(item2).toHaveAttribute("aria-checked", "true");
    await expect(testId(page, "radio-value")).toContainText("option-2");
  });
});
