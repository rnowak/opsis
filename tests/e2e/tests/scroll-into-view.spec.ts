import { test, expect } from "@playwright/test";

test.describe("Scroll into view", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto("/test/scroll-into-view");
    await page.waitForSelector("[data-testid='scroll-into-view-page']");
  });

  test("arrow key navigation keeps focused item visible in scrollable list", async ({
    page,
  }) => {
    // Open the select (26 items, max-h-72 ≈ 288px, so items overflow)
    await page.getByTestId("scroll-select-trigger").click();
    await page.waitForSelector("[data-slot='select-content']:not(.hidden)");

    const content = page.locator("[data-slot='select-content']");

    // Navigate down many times to reach items below the fold
    for (let i = 0; i < 20; i++) {
      await page.keyboard.press("ArrowDown");
    }

    // The focused item should be visible within the scroll container
    const focused = page.locator("[data-slot='select-item']:focus");
    await expect(focused).toBeVisible();

    // Verify the focused item's text (should be around "Uniform" — 21st item)
    const text = await focused.textContent();
    expect(text?.trim()).toBeTruthy();

    // Check that the focused element is within the viewport of the scroll container
    const contentBox = await content.boundingBox();
    const focusedBox = await focused.boundingBox();
    expect(contentBox).toBeTruthy();
    expect(focusedBox).toBeTruthy();
    if (contentBox && focusedBox) {
      // Focused item top should be >= content top
      expect(focusedBox.y).toBeGreaterThanOrEqual(contentBox.y - 1);
      // Focused item bottom should be <= content bottom
      expect(focusedBox.y + focusedBox.height).toBeLessThanOrEqual(
        contentBox.y + contentBox.height + 1
      );
    }
  });

  test("typeahead to off-screen item scrolls it into view", async ({
    page,
  }) => {
    await page.getByTestId("scroll-select-trigger").click();
    await page.waitForSelector("[data-slot='select-content']:not(.hidden)");

    const content = page.locator("[data-slot='select-content']");

    // Type 'z' to jump to Zulu (last item, definitely off-screen)
    await page.keyboard.press("z");

    const focused = page.locator("[data-slot='select-item']:focus");
    await expect(focused).toHaveText(/Zulu/);

    // Verify the focused item is within the visible area of the container
    const contentBox = await content.boundingBox();
    const focusedBox = await focused.boundingBox();
    expect(contentBox).toBeTruthy();
    expect(focusedBox).toBeTruthy();
    if (contentBox && focusedBox) {
      expect(focusedBox.y).toBeGreaterThanOrEqual(contentBox.y - 1);
      expect(focusedBox.y + focusedBox.height).toBeLessThanOrEqual(
        contentBox.y + contentBox.height + 1
      );
    }
  });

  test("navigating back up scrolls item into view", async ({ page }) => {
    await page.getByTestId("scroll-select-trigger").click();
    await page.waitForSelector("[data-slot='select-content']:not(.hidden)");

    const content = page.locator("[data-slot='select-content']");

    // Go to bottom
    await page.keyboard.press("z");
    await expect(page.locator("[data-slot='select-item']:focus")).toHaveText(
      /Zulu/
    );

    // Wait for buffer reset then navigate to top with typeahead
    await page.waitForTimeout(600);
    await page.keyboard.press("a");
    const focused = page.locator("[data-slot='select-item']:focus");
    await expect(focused).toHaveText(/Alpha/);

    // Alpha should be visible
    const contentBox = await content.boundingBox();
    const focusedBox = await focused.boundingBox();
    expect(contentBox).toBeTruthy();
    expect(focusedBox).toBeTruthy();
    if (contentBox && focusedBox) {
      expect(focusedBox.y).toBeGreaterThanOrEqual(contentBox.y - 1);
      expect(focusedBox.y + focusedBox.height).toBeLessThanOrEqual(
        contentBox.y + contentBox.height + 1
      );
    }
  });
});
