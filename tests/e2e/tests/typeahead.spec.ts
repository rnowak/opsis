import { test, expect } from "@playwright/test";

test.describe("Typeahead (Select)", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto("/test/select");
    await page.waitForSelector("[data-testid='select-page']");
  });

  test("single character jumps to first matching item", async ({ page }) => {
    // Open the select
    await page.getByTestId("select-trigger").click();
    await page.waitForSelector("[data-slot='select-content']:not(.hidden)");

    // Type 'c' — should jump to Cherry (first "C" item)
    await page.keyboard.press("c");
    const focused = page.locator("[data-slot='select-item']:focus");
    await expect(focused).toHaveText(/Cherry/);
  });

  test("single character cycles through matches on repeated press", async ({
    page,
  }) => {
    await page.getByTestId("select-trigger").click();
    await page.waitForSelector("[data-slot='select-content']:not(.hidden)");

    // Type 'c' — Cherry
    await page.keyboard.press("c");
    let focused = page.locator("[data-slot='select-item']:focus");
    await expect(focused).toHaveText(/Cherry/);

    // Wait for buffer reset then type 'c' again — should cycle to Carrot
    await page.waitForTimeout(600);
    await page.keyboard.press("c");
    focused = page.locator("[data-slot='select-item']:focus");
    await expect(focused).toHaveText(/Carrot/);
  });

  test("multi-character typeahead narrows matches", async ({ page }) => {
    await page.getByTestId("select-trigger").click();
    await page.waitForSelector("[data-slot='select-content']:not(.hidden)");

    // Type 'ca' quickly — should match Carrot (not Cherry)
    await page.keyboard.press("c");
    await page.keyboard.press("a");
    const focused = page.locator("[data-slot='select-item']:focus");
    await expect(focused).toHaveText(/Carrot/);
  });

  test("typeahead buffer resets after timeout", async ({ page }) => {
    await page.getByTestId("select-trigger").click();
    await page.waitForSelector("[data-slot='select-content']:not(.hidden)");

    // Type 'b' — Banana
    await page.keyboard.press("b");
    let focused = page.locator("[data-slot='select-item']:focus");
    await expect(focused).toHaveText(/Banana/);

    // Wait for timeout, then type 'a' — should match Apple (fresh search)
    await page.waitForTimeout(600);
    await page.keyboard.press("a");
    focused = page.locator("[data-slot='select-item']:focus");
    await expect(focused).toHaveText(/Apple/);
  });

  test("typeahead does not interfere with arrow key navigation", async ({
    page,
  }) => {
    await page.getByTestId("select-trigger").click();
    await page.waitForSelector("[data-slot='select-content']:not(.hidden)");

    // Type 'c' — Cherry
    await page.keyboard.press("c");
    let focused = page.locator("[data-slot='select-item']:focus");
    await expect(focused).toHaveText(/Cherry/);

    // ArrowDown — should move to next item (Carrot)
    await page.keyboard.press("ArrowDown");
    focused = page.locator("[data-slot='select-item']:focus");
    await expect(focused).toHaveText(/Carrot/);
  });
});

test.describe("Typeahead (Dropdown)", () => {
  test.beforeEach(async ({ page }) => {
    await page.goto("/test/dropdown");
    await page.waitForSelector("[data-testid='dropdown-page']");
  });

  test("single character jumps to matching menu item", async ({ page }) => {
    await page.getByTestId("dropdown-trigger").click();
    await page.waitForSelector(
      "[data-slot='dropdown-menu-content']:not(.hidden)"
    );

    // Type 'p' — should jump to Paste (first "P" item)
    await page.keyboard.press("p");
    const focused = page.locator("[role='menuitem']:focus");
    await expect(focused).toHaveText(/Paste/);
  });

  test("multi-character narrows dropdown matches", async ({ page }) => {
    await page.getByTestId("dropdown-trigger").click();
    await page.waitForSelector(
      "[data-slot='dropdown-menu-content']:not(.hidden)"
    );

    // Type 'co' — should match Copy
    await page.keyboard.press("c");
    await page.keyboard.press("o");
    const focused = page.locator("[role='menuitem']:focus");
    await expect(focused).toHaveText(/Copy/);
  });

  test("typeahead + Enter activates the matched item", async ({ page }) => {
    await page.getByTestId("dropdown-trigger").click();
    await page.waitForSelector(
      "[data-slot='dropdown-menu-content']:not(.hidden)"
    );

    // Type 'd' — Delete, then Enter
    await page.keyboard.press("d");
    await page.keyboard.press("Enter");

    await expect(page.getByTestId("dropdown-last-action")).toHaveText(
      "Last action: delete"
    );
  });
});
