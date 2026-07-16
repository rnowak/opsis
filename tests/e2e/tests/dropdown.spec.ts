import { test, expect, gotoReady, testId } from "./fixtures";

test.describe("Dropdown Menu", () => {
  test.beforeEach(async ({ page }) => {
    await gotoReady(page, "/test/dropdown");
  });

  test("opens when trigger is clicked", async ({ page }) => {
    await testId(page, "dropdown-trigger").click();
    const content = page.locator("[data-slot='dropdown-menu-content']");
    await expect(content).toHaveAttribute("data-state", "open");
  });

  test("has correct ARIA roles", async ({ page }) => {
    await testId(page, "dropdown-trigger").click();
    const content = page.locator("[data-slot='dropdown-menu-content']");
    await expect(content).toHaveAttribute("role", "menu");

    const items = page.locator("[role='menuitem']");
    await expect(items).toHaveCount(4);
  });

  test("auto-focuses first item on open", async ({ page }) => {
    await testId(page, "dropdown-trigger").click();
    await page.waitForTimeout(100);

    const firstItem = testId(page, "dropdown-item-cut");
    await expect(firstItem).toBeFocused();
  });

  test("ArrowDown moves focus to next item", async ({ page }) => {
    await testId(page, "dropdown-trigger").click();
    await page.waitForTimeout(100);

    await page.keyboard.press("ArrowDown");
    await expect(testId(page, "dropdown-item-copy")).toBeFocused();

    await page.keyboard.press("ArrowDown");
    await expect(testId(page, "dropdown-item-paste")).toBeFocused();
  });

  test("ArrowUp moves focus to previous item", async ({ page }) => {
    await testId(page, "dropdown-trigger").click();
    await page.waitForTimeout(100);

    // First item focused, ArrowUp wraps to last
    await page.keyboard.press("ArrowUp");
    await expect(testId(page, "dropdown-item-delete")).toBeFocused();
  });

  test("ArrowDown wraps from last to first", async ({ page }) => {
    await testId(page, "dropdown-trigger").click();
    await page.waitForTimeout(100);

    // Navigate to last item
    await page.keyboard.press("End");
    await expect(testId(page, "dropdown-item-delete")).toBeFocused();

    // ArrowDown should wrap to first
    await page.keyboard.press("ArrowDown");
    await expect(testId(page, "dropdown-item-cut")).toBeFocused();
  });

  test("Home goes to first item", async ({ page }) => {
    await testId(page, "dropdown-trigger").click();
    await page.waitForTimeout(100);

    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Home");
    await expect(testId(page, "dropdown-item-cut")).toBeFocused();
  });

  test("End goes to last item", async ({ page }) => {
    await testId(page, "dropdown-trigger").click();
    await page.waitForTimeout(100);

    await page.keyboard.press("End");
    await expect(testId(page, "dropdown-item-delete")).toBeFocused();
  });

  test("Enter activates focused item and closes menu", async ({ page }) => {
    await testId(page, "dropdown-trigger").click();
    await page.waitForTimeout(100);

    // Navigate to "copy"
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("Enter");

    // Menu should close
    const content = page.locator("[data-slot='dropdown-menu-content']");
    await expect(content).toBeHidden();

    // Action should have fired
    await expect(testId(page, "dropdown-last-action")).toHaveText("Last action: copy");
  });

  test("Escape closes menu", async ({ page }) => {
    await testId(page, "dropdown-trigger").click();
    await page.waitForTimeout(100);

    await page.keyboard.press("Escape");
    const content = page.locator("[data-slot='dropdown-menu-content']");
    await expect(content).toBeHidden();
  });

  test("Escape restores focus to trigger", async ({ page, browserName }) => {
    test.fixme(
      browserName === "webkit",
      "WebKit macOS focus restoration requires system keyboard navigation enabled"
    );
    const trigger = testId(page, "dropdown-trigger");
    await trigger.click();
    await page.waitForTimeout(100);

    await page.keyboard.press("Escape");
    await page.waitForTimeout(300);
    await expect(trigger).toBeFocused();
  });

  test("clicking outside closes menu", async ({ page }) => {
    await testId(page, "dropdown-trigger").click();
    await page.waitForTimeout(100);

    // Click on the page body outside the menu
    await page.locator("body").click({ position: { x: 10, y: 10 }, force: true });
    const content = page.locator("[data-slot='dropdown-menu-content']");
    await expect(content).toBeHidden();
  });

  test("trigger has aria-expanded and aria-haspopup", async ({ page }) => {
    const trigger = testId(page, "dropdown-trigger");

    // Before open
    await expect(trigger).toHaveAttribute("aria-expanded", "false");
    await expect(trigger).toHaveAttribute("aria-haspopup", "menu");

    // After open
    await trigger.click();
    await expect(trigger).toHaveAttribute("aria-expanded", "true");
  });
});
