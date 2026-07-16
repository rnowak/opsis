import { test, expect, gotoReady, testId } from "./fixtures";

test.describe("Command", () => {
  test.beforeEach(async ({ page }) => {
    await gotoReady(page, "/test/command");
  });

  test("has correct ARIA combobox pattern", async ({ page }) => {
    const input = page.locator("[data-slot='command-input']");
    await expect(input).toHaveAttribute("role", "combobox");
    await expect(input).toHaveAttribute("aria-expanded", "true");
    await expect(input).toHaveAttribute("aria-autocomplete", "list");

    // aria-controls points to the listbox
    const controlsId = await input.getAttribute("aria-controls");
    expect(controlsId).toBeTruthy();
    const listbox = page.locator(`#${controlsId}`);
    await expect(listbox).toHaveAttribute("role", "listbox");
  });

  test("items have role=option and aria-selected", async ({ page }) => {
    const items = page.locator("[role='option']");
    await expect(items).toHaveCount(5);

    // Initially none are selected
    for (const item of await items.all()) {
      await expect(item).toHaveAttribute("aria-selected", "false");
    }
  });

  test("ArrowDown selects first item", async ({ page }) => {
    const input = page.locator("[data-slot='command-input']");
    await input.focus();
    await page.keyboard.press("ArrowDown");

    const firstItem = testId(page, "command-item-apple");
    await expect(firstItem).toHaveAttribute("data-selected", "true");
    await expect(firstItem).toHaveAttribute("aria-selected", "true");

    // Input still has focus (combobox pattern)
    await expect(input).toBeFocused();

    // aria-activedescendant points to selected item
    const activeDesc = await input.getAttribute("aria-activedescendant");
    const itemId = await firstItem.getAttribute("id");
    expect(activeDesc).toBe(itemId);
  });

  test("ArrowDown moves selection through items", async ({ page }) => {
    const input = page.locator("[data-slot='command-input']");
    await input.focus();

    await page.keyboard.press("ArrowDown"); // apple
    await page.keyboard.press("ArrowDown"); // banana
    await expect(testId(page, "command-item-banana")).toHaveAttribute("data-selected", "true");
    await expect(testId(page, "command-item-apple")).toHaveAttribute("data-selected", "false");

    await page.keyboard.press("ArrowDown"); // cherry
    await expect(testId(page, "command-item-cherry")).toHaveAttribute("data-selected", "true");
  });

  test("ArrowUp moves selection backwards", async ({ page }) => {
    const input = page.locator("[data-slot='command-input']");
    await input.focus();

    // ArrowUp from no selection goes to last item
    await page.keyboard.press("ArrowUp");
    await expect(testId(page, "command-item-broccoli")).toHaveAttribute("data-selected", "true");
  });

  test("ArrowDown wraps from last to first", async ({ page }) => {
    const input = page.locator("[data-slot='command-input']");
    await input.focus();

    await page.keyboard.press("End"); // last item
    await expect(testId(page, "command-item-broccoli")).toHaveAttribute("data-selected", "true");

    await page.keyboard.press("ArrowDown"); // wraps to first
    await expect(testId(page, "command-item-apple")).toHaveAttribute("data-selected", "true");
  });

  test("Home goes to first item", async ({ page }) => {
    const input = page.locator("[data-slot='command-input']");
    await input.focus();

    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Home");
    await expect(testId(page, "command-item-apple")).toHaveAttribute("data-selected", "true");
  });

  test("End goes to last item", async ({ page }) => {
    const input = page.locator("[data-slot='command-input']");
    await input.focus();

    await page.keyboard.press("End");
    await expect(testId(page, "command-item-broccoli")).toHaveAttribute("data-selected", "true");
  });

  test("Enter activates selected item", async ({ page }) => {
    const input = page.locator("[data-slot='command-input']");
    await input.focus();

    await page.keyboard.press("ArrowDown"); // apple
    await page.keyboard.press("ArrowDown"); // banana
    await page.keyboard.press("Enter");

    await expect(testId(page, "command-last-selected")).toHaveText("Selected: banana");
  });

  test("filtering works and selection resets", async ({ page }) => {
    const input = page.locator("[data-slot='command-input']");
    await input.focus();

    // Select first item
    await page.keyboard.press("ArrowDown");
    await expect(testId(page, "command-item-apple")).toHaveAttribute("data-selected", "true");

    // Type to filter — selection should reset
    await input.fill("car");
    await page.waitForTimeout(100);

    // Only "Carrot" should be visible
    await expect(testId(page, "command-item-carrot")).toBeVisible();
    await expect(testId(page, "command-item-apple")).toBeHidden();
    await expect(testId(page, "command-item-banana")).toBeHidden();

    // Selection was reset — no item selected
    await expect(testId(page, "command-item-carrot")).toHaveAttribute("data-selected", "false");

    // Arrow down selects the only visible item
    await page.keyboard.press("ArrowDown");
    await expect(testId(page, "command-item-carrot")).toHaveAttribute("data-selected", "true");
  });

  test("Enter on filtered item activates it", async ({ page }) => {
    const input = page.locator("[data-slot='command-input']");
    await input.focus();
    await input.fill("cher");
    await page.waitForTimeout(100);

    await page.keyboard.press("ArrowDown"); // cherry (only visible)
    await page.keyboard.press("Enter");

    await expect(testId(page, "command-last-selected")).toHaveText("Selected: cherry");
  });

  test("empty state shows when no items match", async ({ page }) => {
    const input = page.locator("[data-slot='command-input']");
    await input.fill("zzzznotfound");
    await page.waitForTimeout(100);

    const empty = page.locator("[data-slot='command-empty']");
    await expect(empty).toBeVisible();
    await expect(empty).toHaveText("No results found.");
  });
});
