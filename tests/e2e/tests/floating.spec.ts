import { test, expect } from "@playwright/test";

test.describe("Floating positioning", () => {
  test("select near bottom flips to open above", async ({ page }) => {
    // Use the scroll-into-view page which has a select
    await page.goto("/test/scroll-into-view");
    await page.waitForSelector("[data-testid='scroll-into-view-page']");

    // Move the trigger near the bottom of the viewport using JS
    await page.evaluate(() => {
      const trigger = document.querySelector(
        "[data-testid='scroll-select-trigger']"
      ) as HTMLElement;
      if (trigger) {
        const parent = trigger.closest("[data-slot='select']") as HTMLElement;
        if (parent) {
          parent.style.position = "fixed";
          parent.style.bottom = "20px";
          parent.style.left = "50px";
        }
      }
    });

    // Open the select
    await page.getByTestId("scroll-select-trigger").click();
    await page.waitForSelector("[data-slot='select-content']:not(.hidden)");

    // The content should appear ABOVE the trigger (flipped)
    const triggerBox = await page.getByTestId("scroll-select-trigger").boundingBox();
    const content = page.locator("[data-slot='select-content']");
    const contentBox = await content.boundingBox();

    expect(triggerBox).toBeTruthy();
    expect(contentBox).toBeTruthy();
    if (triggerBox && contentBox) {
      // Content bottom should be above (or equal to) trigger top
      expect(contentBox.y + contentBox.height).toBeLessThanOrEqual(
        triggerBox.y + 5
      );
    }
  });

  test("select with space below opens downward normally", async ({ page }) => {
    await page.goto("/test/scroll-into-view");
    await page.waitForSelector("[data-testid='scroll-into-view-page']");

    // Trigger is near the top (default position) — should open below
    await page.getByTestId("scroll-select-trigger").click();
    await page.waitForSelector("[data-slot='select-content']:not(.hidden)");

    const triggerBox = await page.getByTestId("scroll-select-trigger").boundingBox();
    const content = page.locator("[data-slot='select-content']");
    const contentBox = await content.boundingBox();

    expect(triggerBox).toBeTruthy();
    expect(contentBox).toBeTruthy();
    if (triggerBox && contentBox) {
      // Content top should be below trigger bottom
      expect(contentBox.y).toBeGreaterThanOrEqual(
        triggerBox.y + triggerBox.height - 5
      );
    }
  });
});
