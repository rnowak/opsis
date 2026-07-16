import { test, expect, gotoReady, testId } from "./fixtures";

test.describe("Popover", () => {
  test.beforeEach(async ({ page }) => {
    await gotoReady(page, "/test/popover");
  });

  test("popover opens on trigger click", async ({ page }) => {
    const trigger = testId(page, "popover-trigger");
    const content = page.locator("[data-slot='popover-content']");

    await expect(content).toBeHidden();
    await trigger.click();
    await expect(content).toBeVisible();
  });

  test("trigger has aria-expanded and aria-haspopup", async ({ page }) => {
    const trigger = testId(page, "popover-trigger");

    await expect(trigger).toHaveAttribute("aria-expanded", "false");
    await expect(trigger).toHaveAttribute("aria-haspopup", "dialog");

    await trigger.click();
    await expect(trigger).toHaveAttribute("aria-expanded", "true");
  });

  test("popover content has role=dialog", async ({ page }) => {
    const trigger = testId(page, "popover-trigger");
    await trigger.click();

    const content = page.locator("[data-slot='popover-content']");
    await expect(content).toHaveAttribute("role", "dialog");
  });

  test("auto-focuses first focusable element on open", async ({ page }) => {
    const trigger = testId(page, "popover-trigger");
    await trigger.click();

    // The input inside the popover should get focus
    const input = testId(page, "popover-input");
    await expect(input).toBeFocused();
  });

  test("Escape closes popover", async ({ page }) => {
    const trigger = testId(page, "popover-trigger");
    const content = page.locator("[data-slot='popover-content']");

    await trigger.click();
    await expect(content).toBeVisible();

    await page.keyboard.press("Escape");
    await expect(content).toBeHidden();
  });

  test("focus restores to trigger on close", async ({ page, browserName }) => {
    test.skip(browserName === "webkit", "WebKit macOS doesn't reliably refocus buttons");
    const trigger = testId(page, "popover-trigger");

    await trigger.click();
    // Wait for auto-focus
    await expect(testId(page, "popover-input")).toBeFocused();

    // Close via Escape
    await page.keyboard.press("Escape");

    // Focus should return to trigger
    await expect(trigger).toBeFocused();
  });

  test("clicking outside closes popover", async ({ page }) => {
    const trigger = testId(page, "popover-trigger");
    const content = page.locator("[data-slot='popover-content']");

    await trigger.click();
    await expect(content).toBeVisible();

    // Click outside (the backdrop catches this)
    await page.locator("body").click({ position: { x: 5, y: 5 } });
    await expect(content).toBeHidden();
  });
});
