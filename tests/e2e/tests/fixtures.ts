/**
 * Shared test fixtures for opsis Playwright tests.
 *
 * Handles WASM/CSR readiness, provides navigation helpers,
 * and data-testid shortcuts.
 */
import { test as base, expect, type Page } from "@playwright/test";

/**
 * Wait for the WASM app to mount and be interactive.
 *
 * In CSR mode (Trunk), the body is empty until WASM loads and
 * Leptos mounts the app. We wait for a `data-ready="true"` attribute
 * on the app root, set by our test harness after mount_to_body().
 */
export async function waitForReady(page: Page): Promise<void> {
  await page.waitForSelector("[data-ready=true]", { timeout: 30_000 });
}

/**
 * Navigate to a route and wait for WASM readiness.
 */
export async function gotoReady(page: Page, path: string): Promise<void> {
  await page.goto(path);
  await waitForReady(page);
}

/**
 * Shorthand for page.getByTestId().
 */
export function testId(page: Page, id: string) {
  return page.getByTestId(id);
}

/**
 * Get all focusable elements within a container.
 */
export async function getFocusableElements(page: Page, containerSelector: string) {
  return page.locator(containerSelector).locator(
    'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])'
  );
}

// Re-export base test and expect for convenience
export { expect };
export const test = base;
