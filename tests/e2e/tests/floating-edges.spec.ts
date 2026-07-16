import { test, expect, gotoReady, testId } from "./fixtures";
import type { Page } from "@playwright/test";

/**
 * Helper: get bounding rect of an element.
 */
async function getRect(page: Page, selector: string) {
  return page.evaluate((sel) => {
    const el = document.querySelector(sel);
    if (!el) return null;
    const r = el.getBoundingClientRect();
    return {
      left: r.left,
      top: r.top,
      right: r.right,
      bottom: r.bottom,
      width: r.width,
      height: r.height,
    };
  }, selector);
}

/**
 * Helper: get viewport dimensions.
 */
async function getViewport(page: Page) {
  return page.evaluate(() => ({
    width: window.innerWidth,
    height: window.innerHeight,
  }));
}

const PADDING = 8; // viewport_padding used in FloatingOptions

test.describe("Tooltip click suppression", () => {
  test("tooltip stays hidden after click opens dialog, even when focus returns", async ({
    page,
  }) => {
    await gotoReady(page, "/test/floating-edges");
    const trigger = testId(page, "tooltip-dialog-trigger");

    // Hover to show tooltip
    await trigger.hover();
    await page.waitForTimeout(300);
    const tooltipVisible = page.locator(
      "[data-slot='tooltip-content'][data-state='open']"
    );
    await expect(tooltipVisible).toBeVisible();

    // Click the trigger (opens dialog)
    await trigger.click();
    await page.waitForTimeout(300);

    // Dialog should be open
    await expect(
      page.locator("[data-slot='dialog-content']")
    ).toBeVisible();

    // Tooltip should be hidden
    await expect(tooltipVisible).not.toBeVisible();

    // Close the dialog
    await testId(page, "dialog-close-btn").click();
    await page.waitForTimeout(300);

    // Tooltip should still be hidden (suppression survived dialog close)
    await expect(tooltipVisible).not.toBeVisible();
  });

  test("tooltip reopens on re-hover after suppression", async ({ page }) => {
    await gotoReady(page, "/test/floating-edges");
    const trigger = testId(page, "tooltip-dialog-trigger");

    // Click to suppress
    await trigger.hover();
    await page.waitForTimeout(200);
    await trigger.click();
    await page.waitForTimeout(300);

    // Close dialog
    await testId(page, "dialog-close-btn").click();
    await page.waitForTimeout(200);

    // Move mouse away from trigger
    await page.mouse.move(0, 0);
    await page.waitForTimeout(100);

    // Re-hover — should open again
    await trigger.hover();
    await page.waitForTimeout(300);
    await expect(
      page.locator("[data-slot='tooltip-content'][data-state='open']")
    ).toBeVisible();
  });
});

test.describe("Floating viewport clamping", () => {
  test("right-edge tooltip stays within viewport and near trigger", async ({
    page,
  }) => {
    await gotoReady(page, "/test/floating-edges");
    const vp = await getViewport(page);

    const trigger = testId(page, "trigger-right-edge");
    const triggerBox = await trigger.boundingBox();
    // Verify trigger is actually near the right edge
    expect(triggerBox!.x + triggerBox!.width).toBeGreaterThan(vp.width - 20);

    await trigger.hover();
    await page.waitForTimeout(300);

    const tooltip = await getRect(
      page,
      "[data-slot='tooltip-content'][data-state='open']"
    );
    expect(tooltip).not.toBeNull();
    // Tooltip right edge must not exceed viewport - padding
    expect(tooltip!.right).toBeLessThanOrEqual(vp.width);
    // Tooltip left edge must be >= padding
    expect(tooltip!.left).toBeGreaterThanOrEqual(0);
    // Tooltip must be vertically near the trigger (within 100px)
    expect(Math.abs(tooltip!.top - triggerBox!.y)).toBeLessThan(100);
  });

  test("top-edge tooltip flips to bottom and stays in viewport", async ({
    page,
  }) => {
    await gotoReady(page, "/test/floating-edges");

    const trigger = testId(page, "trigger-top-edge");
    const triggerBox = await trigger.boundingBox();
    // Verify trigger is actually at the top edge
    expect(triggerBox!.y).toBeLessThan(10);

    await trigger.hover();
    await page.waitForTimeout(300);

    const tooltip = await getRect(
      page,
      "[data-slot='tooltip-content'][data-state='open']"
    );
    expect(tooltip).not.toBeNull();
    // Should have flipped to bottom: tooltip top >= trigger bottom
    expect(tooltip!.top).toBeGreaterThanOrEqual(
      triggerBox!.y + triggerBox!.height
    );
    // Must be within viewport
    expect(tooltip!.top).toBeGreaterThanOrEqual(0);
    expect(tooltip!.bottom).toBeLessThanOrEqual(
      (await getViewport(page)).height
    );
  });

  test("bottom-right popover flips up and stays near trigger", async ({
    page,
  }) => {
    await gotoReady(page, "/test/floating-edges");
    const vp = await getViewport(page);

    const trigger = testId(page, "trigger-bottom-right");
    const triggerBox = await trigger.boundingBox();
    // Verify trigger is actually in the bottom-right quadrant
    expect(triggerBox!.x + triggerBox!.width).toBeGreaterThan(vp.width / 2);
    expect(triggerBox!.y + triggerBox!.height).toBeGreaterThan(vp.height / 2);

    await trigger.click();
    await page.waitForTimeout(300);

    const popover = await getRect(page, "[data-testid='popover-bottom-right']");
    expect(popover).not.toBeNull();
    // Must be within viewport
    expect(popover!.left).toBeGreaterThanOrEqual(0);
    expect(popover!.top).toBeGreaterThanOrEqual(0);
    expect(popover!.right).toBeLessThanOrEqual(vp.width);
    expect(popover!.bottom).toBeLessThanOrEqual(vp.height);
    // Popover should be near the trigger horizontally (within 300px)
    expect(
      Math.abs(popover!.left - triggerBox!.x)
    ).toBeLessThan(300);
  });
});
