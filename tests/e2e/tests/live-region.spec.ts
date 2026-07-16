import { test, expect } from "@playwright/test";

test.describe("LiveRegion", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto("/test/live-region");
    await page.waitForSelector("[data-testid='live-region-page']");
  });

  test("polite live region has correct aria attributes", async ({ page }) => {
    const regions = page.locator("[data-slot='live-region']");
    const polite = regions.nth(0);

    await expect(polite).toHaveAttribute("aria-live", "polite");
    await expect(polite).toHaveAttribute("aria-atomic", "true");
    // Initially empty
    await expect(polite).toHaveText("");
  });

  test("assertive live region has correct aria attributes and role", async ({
    page,
  }) => {
    const regions = page.locator("[data-slot='live-region']");
    const assertive = regions.nth(1);

    await expect(assertive).toHaveAttribute("aria-live", "assertive");
    await expect(assertive).toHaveAttribute("aria-atomic", "true");
    await expect(assertive).toHaveAttribute("role", "alert");
  });

  test("polite announcement updates region content", async ({ page }) => {
    await page.getByTestId("announce-polite").click();

    const regions = page.locator("[data-slot='live-region']");
    const polite = regions.nth(0);
    await expect(polite).toHaveText("Item added successfully");
  });

  test("assertive announcement updates region content", async ({ page }) => {
    await page.getByTestId("announce-assertive").click();

    const regions = page.locator("[data-slot='live-region']");
    const assertive = regions.nth(1);
    await expect(assertive).toHaveText("Error: connection lost");
  });

  test("live region is visually hidden but present in DOM", async ({
    page,
  }) => {
    const region = page.locator("[data-slot='live-region']").nth(0);

    // Element exists in DOM
    await expect(region).toBeAttached();

    // But is visually hidden (1px × 1px with overflow hidden)
    const box_ = await region.boundingBox();
    // BoundingBox may report very small dimensions due to sr-only
    if (box_) {
      expect(box_.width).toBeLessThanOrEqual(1);
      expect(box_.height).toBeLessThanOrEqual(1);
    }
  });

  test("clearing resets region content", async ({ page }) => {
    // Set a message then clear
    await page.getByTestId("announce-polite").click();
    const regions = page.locator("[data-slot='live-region']");
    const polite = regions.nth(0);
    await expect(polite).toHaveText("Item added successfully");

    await page.getByTestId("announce-clear").click();
    await expect(polite).toHaveText("");
  });
});
