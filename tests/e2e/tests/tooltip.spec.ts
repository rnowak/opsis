import { test, expect, gotoReady, testId } from "./fixtures";

test.describe("Tooltip", () => {
  test.beforeEach(async ({ page }) => {
    await gotoReady(page, "/test/tooltip");
  });

  test("tooltip content has role=tooltip", async ({ page }) => {
    const content = page.locator("[data-slot='tooltip-content']").first();
    await expect(content).toHaveAttribute("role", "tooltip");
  });

  test("tooltip shows on hover", async ({ page }) => {
    const trigger = testId(page, "tooltip-trigger");
    const content = page.locator("[data-slot='tooltip-content']").first();

    // Initially hidden
    await expect(content).toBeHidden();

    // Hover shows tooltip
    await trigger.hover();
    await expect(content).toBeVisible();
  });

  test("tooltip hides on mouse leave", async ({ page }) => {
    const trigger = testId(page, "tooltip-trigger");
    const content = page.locator("[data-slot='tooltip-content']").first();

    await trigger.hover();
    await expect(content).toBeVisible();

    // Move away
    await page.locator("body").hover({ position: { x: 0, y: 0 } });
    await expect(content).toBeHidden();
  });

  // WebKit on macOS doesn't Tab-focus buttons by default (system preference).
  // These tests verify the focusin behavior works; covered by Firefox.
  test("tooltip shows on keyboard focus @fixme:webkit", async ({ page, browserName }) => {
    test.skip(browserName === "webkit", "WebKit macOS Tab-focus requires system keyboard navigation setting");
    const content = page.locator("[data-slot='tooltip-content']").first();

    // Tab to the trigger
    await page.keyboard.press("Tab");
    await expect(content).toBeVisible();
  });

  test("Escape dismisses tooltip on keyboard focus @fixme:webkit", async ({ page, browserName }) => {
    test.skip(browserName === "webkit", "WebKit macOS Tab-focus requires system keyboard navigation setting");
    const content = page.locator("[data-slot='tooltip-content']").first();

    // Tab to trigger → tooltip shows
    await page.keyboard.press("Tab");
    await expect(content).toBeVisible();

    // Escape should dismiss
    await page.keyboard.press("Escape");
    await expect(content).toBeHidden();
  });

  test("trigger has aria-describedby pointing to tooltip content", async ({ page }) => {
    const trigger = testId(page, "tooltip-trigger");

    // Check aria-describedby is set
    const describedBy = await trigger.getAttribute("aria-describedby");
    expect(describedBy).toBeTruthy();

    // The ID should match a tooltip content element
    const tooltipEl = page.locator(`#${describedBy}`);
    await expect(tooltipEl).toHaveAttribute("role", "tooltip");
  });

  test("tooltip content has unique ID", async ({ page }) => {
    const tooltips = page.locator("[data-slot='tooltip-content']");
    const ids: string[] = [];
    for (const el of await tooltips.all()) {
      const id = await el.getAttribute("id");
      expect(id).toBeTruthy();
      ids.push(id!);
    }
    // All IDs should be unique
    expect(new Set(ids).size).toBe(ids.length);
  });

  test("multiple tooltips work independently", async ({ page }) => {
    const content1 = page.locator("[data-slot='tooltip-content']").first();
    const content2 = page.locator("[data-slot='tooltip-content']").nth(1);

    // Hover first trigger
    await testId(page, "tooltip-trigger").hover();
    await expect(content1).toBeVisible();
    await expect(content2).toBeHidden();

    // Hover second trigger
    await testId(page, "tooltip-trigger-2").hover();
    await page.waitForTimeout(100);
    await expect(content2).toBeVisible();
  });
});
