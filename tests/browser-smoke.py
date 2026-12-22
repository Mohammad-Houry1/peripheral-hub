"""Optional browser smoke test: npm run dev, pip install playwright,
python -m playwright install chromium, python tests/browser-smoke.py.
The browser preview is explicitly simulated. No HID commands run here.
Set CHROMIUM_EXECUTABLE_PATH to use an existing compatible browser binary.
"""
import os
from playwright.sync_api import sync_playwright

with sync_playwright() as p:
    options = {"headless": True}
    if os.environ.get("CHROMIUM_EXECUTABLE_PATH"):
        options["executable_path"] = os.environ["CHROMIUM_EXECUTABLE_PATH"]
    browser = p.chromium.launch(**options)
    page = browser.new_page(viewport={"width": 1280, "height": 900})
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.goto("http://127.0.0.1:1420/", wait_until="networkidle")
    assert page.locator("img").count() == 3
    page.get_by_role("button", name="Device settings").first.click()
    page.get_by_role("button", name="Apply DPI").click()
    page.get_by_role("button", name="Confirm", exact=True).click()
    page.get_by_text("Mouse settings: Preview only", exact=False).wait_for()
    page.get_by_role("button", name="Lighting", exact=True).click()
    page.get_by_role("complementary").get_by_role("button", name="Activity", exact=True).click()
    page.get_by_text("Battery history", exact=True).wait_for()
    page.get_by_role("button", name="Settings", exact=True).click()
    page.get_by_text("Hardware diagnostics", exact=True).wait_for()
    page.get_by_role("button", name="Save settings", exact=True).click()
    page.get_by_text("Settings saved", exact=True).wait_for()
    page.get_by_role("button", name="Profiles", exact=True).click()
    page.get_by_label("Profile name").fill("Desk")
    page.get_by_role("button", name="Add profile").click()
    page.get_by_text("Desk profile added", exact=True).wait_for()
    page.get_by_role("button", name="Overview", exact=True).click()
    page.set_viewport_size({"width": 580, "height": 800})
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth + 1")
    assert not errors, errors
    browser.close()
    print("Browser preview smoke checks passed.")
