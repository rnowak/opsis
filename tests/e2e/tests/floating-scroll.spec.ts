import { test, expect, gotoReady, testId } from "./fixtures";

test("open popover follows its trigger when a scroll container moves", async ({ page }) => {
  await gotoReady(page, "/test/floating-scroll");
  const trigger = testId(page, "scroll-popover-trigger");
  await trigger.scrollIntoViewIfNeeded();
  await trigger.click();
  const content = page.locator("[data-slot='popover-content']");
  await expect(content).toBeVisible();

  const gap = async () => {
    const t = await trigger.boundingBox();
    const c = await content.boundingBox();
    return c!.y - (t!.y + t!.height);
  };
  await expect.poll(gap).toBeGreaterThan(0);
  await page.waitForTimeout(400);
  const before = await gap();
  await testId(page, "scroller").evaluate((el) => {
    el.scrollTop += 30;
  });
  await expect.poll(gap).toBeCloseTo(before, 0);
  const t2 = await trigger.boundingBox();
  const c2 = await content.boundingBox();
  expect(Math.abs(c2!.x - t2!.x)).toBeLessThan(40);
});

test("focus returns to the topmost modal: Sheet opened from a Dialog", async ({ page }) => {
  await gotoReady(page, "/test/floating-scroll");
  await testId(page, "modal-dialog-trigger").click();
  await testId(page, "modal-sheet-trigger").click();
  await expect(testId(page, "sheet-action")).toBeFocused();

  await testId(page, "modal-outside-input").evaluate((el) => (el as HTMLElement).focus());
  await expect(page.locator("[data-slot='sheet-content']").locator(":focus")).toHaveCount(1);

  await page.keyboard.press("Escape");
  await expect(page.locator("[data-slot='sheet-content']")).toHaveCount(0);
  await expect(page.locator("[data-slot='dialog-content']")).toBeVisible();
});
