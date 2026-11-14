import { expect, test } from "@playwright/test";

const encodeTokenPart = (value: object) =>
  Buffer.from(JSON.stringify(value)).toString("base64url");

const authToken = [
  encodeTokenPart({ alg: "none", typ: "JWT" }),
  encodeTokenPart({
    sub: "test-user",
    name: "Test User",
    email: "test@example.com",
    exp: Math.floor(Date.now() / 1000) + 3600,
  }),
  "test-signature",
].join(".");

test("entity index loads, paginates, and deletes through the Leptos API flow", async ({
  page,
}) => {
  const requestedPages: string[] = [];
  let deleteRequests = 0;

  await page.route("**/api/auth/login", async (route) => {
    await route.fulfill({
      json: {
        token: authToken,
        user: {
          id: "test-user",
          name: "Test User",
          email: "test@example.com",
        },
        authenticated: true,
      },
    });
  });
  await page.route("**/api/v1/admin/me", async (route) => {
    await route.fulfill({
      json: {
        id: "test-user",
        name: "Test User",
        email: "test@example.com",
      },
    });
  });

  await page.route("**/api/v1/admin/entities**", async (route) => {
    const request = route.request();
    expect(request.headers().authorization?.startsWith("Bearer ")).toBe(true);

    if (request.method() === "DELETE") {
      deleteRequests += 1;
      await route.fulfill({ json: { success: true } });
      return;
    }

    const requestedPage = new URL(request.url()).searchParams.get("page") ?? "1";
    requestedPages.push(requestedPage);

    if (requestedPage === "2") {
      await route.fulfill({
        json: {
          data: [
            {
              id: "entities:third",
              name: "Third entity",
              identifier: "third_entity",
              created_at: "2025-01-03T00:00:00Z",
              updated_at: "2025-01-03T00:00:00Z",
            },
          ],
          pagination: {
            total: 26,
            per_page: 25,
            current_page: 2,
            last_page: 2,
          },
        },
      });
      return;
    }

    await route.fulfill({
      json: {
        data: [
          {
            id: "entities:first",
            name: "First entity",
            identifier: "first_entity",
            created_at: "2025-01-01T00:00:00Z",
            updated_at: "2025-01-01T00:00:00Z",
          },
          {
            id: "entities:second",
            name: "Second entity",
            identifier: "second_entity",
            created_at: "2025-01-02T00:00:00Z",
            updated_at: "2025-01-02T00:00:00Z",
          },
        ],
        pagination: {
          total: deleteRequests > 0 ? 25 : 26,
          per_page: 25,
          current_page: 1,
          last_page: deleteRequests > 0 ? 1 : 2,
        },
      },
    });
  });

  await page.goto("/auth/login");
  await page.getByRole("button", { name: "Sign in" }).click();
  await expect(page.getByRole("link", { name: "Entities" })).toBeVisible();
  await page.getByRole("link", { name: "Entities" }).click();
  await expect(page).toHaveURL(/\/admin\/entity$/);

  await expect(page.getByText("First entity", { exact: true })).toBeVisible();
  await expect(page.getByText("Second entity", { exact: true })).toBeVisible();
  await expect(page.locator("tbody tr")).toHaveCount(2);

  const nextButton = page.locator(
    'button:has(i[data-feather="chevron-right"])',
  );
  await expect(nextButton).toHaveText("Next");
  await nextButton.click();
  await expect(page.getByText("Third entity", { exact: true })).toBeVisible();

  await page.getByRole("button", { name: "Delete entity" }).click();
  const dialog = page.getByRole("dialog");
  await expect(dialog).toBeVisible();
  await dialog.getByRole("button", { name: "Delete", exact: true }).click();

  await expect(page.getByText("First entity", { exact: true })).toBeVisible();
  await expect(page.locator("tbody tr")).toHaveCount(2);
  await expect(page.getByText("25 total")).toBeVisible();
  expect(requestedPages).toEqual(["1", "2", "1"]);
  expect(deleteRequests).toBe(1);
});
