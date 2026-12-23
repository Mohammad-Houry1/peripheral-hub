"""Optional browser smoke test: npm run dev, pip install playwright,
python -m playwright install chromium, python tests/browser-smoke.py.
The browser preview is explicitly simulated. No HID commands run here.
Set CHROMIUM_EXECUTABLE_PATH to use an existing compatible browser binary.
"""
import json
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
    assert page.locator("main [role=img]").count() == 3
    page.get_by_role("button", name="Device settings").first.click()
    page.get_by_label("Stage 1", exact=True).fill("450")
    page.get_by_role("button", name="Apply changes").click()
    page.get_by_role("button", name="Confirm", exact=True).click()
    page.get_by_text("Mouse settings: Preview only", exact=False).wait_for()
    page.get_by_role("button", name="Lighting", exact=True).click()
    page.get_by_role("complementary").get_by_role("button", name="Activity", exact=True).click()
    page.get_by_text("Battery history", exact=True).wait_for()
    page.get_by_role("button", name="Settings", exact=True).click()
    page.get_by_text("Hardware report", exact=True).wait_for()
    page.get_by_role("switch", name="Mute notifications").dispatch_event("click")
    page.get_by_text("Notifications muted", exact=True).wait_for()
    page.get_by_role("button", name="Profiles", exact=True).click()
    page.get_by_label("Profile name").fill("Desk")
    page.get_by_role("button", name="Add profile").click()
    page.get_by_text("Desk profile added", exact=True).wait_for()
    page.get_by_role("button", name="Overview", exact=True).click()
    page.set_viewport_size({"width": 580, "height": 800})
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth + 1")
    assert not errors, errors

    # Checks for fixed bugs. Each gets a fresh page; `swaps` edits a source file on its way to
    # the browser, to simulate hardware answers the preview doesn't give.
    def fresh(path=None, swaps=None, storage=None):
        page = browser.new_context(viewport={"width": 1280, "height": 900}).new_page()
        page.set_default_timeout(5000)

        def swap(route):
            body = route.fetch().text()
            for old, new in swaps.items():
                assert old in body, old
                body = body.replace(old, new)
            route.fulfill(body=body, content_type="text/javascript")

        if path:
            page.route(f"**{path}*", swap)
        if storage:
            page.add_init_script(f"localStorage.setItem('sent', {json.dumps(storage)})")
        page.goto("http://127.0.0.1:1420/", wait_until="networkidle")
        return page

    def go(page, name):
        page.get_by_role("complementary").get_by_role("button", name=name).click()

    def send_dpi(page):
        go(page, "Glorious")
        page.get_by_label("Stage 1", exact=True).fill("550")
        page.get_by_role("button", name="Apply changes").click()
        page.get_by_role("button", name="Confirm", exact=True).click()
        page.get_by_text("Mouse settings: Preview only", exact=False).wait_for()
        go(page, "Overview")
        go(page, "Glorious")
        return page.get_by_label("Stage 1", exact=True).input_value()

    def sent_values_are_remembered():
        assert send_dpi(fresh()) == "550"

    def damaged_storage_is_ignored():
        for bad in [
            "{",
            '"x"',
            '{"Debounce":{}}',
            '{"Dpi":{"stages":[400]}}',
            '{"Lighting":{"effect":99,"colors":[]}}',
            '{"Lighting":{"effect":5,"colors":[[1,2,3]],"rate":{},"brightness":50}}',
        ]:
            page = fresh(storage=bad)
            go(page, "Glorious")
            page.get_by_text("DPI sensitivity").wait_for(timeout=3000)
            page.get_by_role("button", name="Apply mouse lighting").wait_for(timeout=3000)

    def a_crashing_page_keeps_the_rest():
        page = fresh("/src/pages/Activity/components/BatteryChart.jsx", {"const days = +range;": "throw new Error('boom');"})
        go(page, "Activity")
        page.get_by_text("This page stopped working").wait_for(timeout=3000)
        go(page, "Overview")
        page.get_by_text("Your devices").wait_for(timeout=3000)

    def settings_save_themselves():
        page = fresh()
        go(page, "Settings")
        low = page.get_by_label("Low battery (%)")

        def saved():
            go(page, "Overview")
            go(page, "Settings")
            return low.input_value()

        low.fill("")
        assert saved() == "20"
        low.fill("8")  # not above the critical level, 10
        page.get_by_text("Enter a number from 1 to 7").wait_for(timeout=3000)
        assert saved() == "20"
        low.fill("20.5")
        assert "." not in low.input_value()
        low.fill("25")
        assert saved() == "25"
        page.get_by_role("switch", name="Mute notifications").dispatch_event("click")
        saved()
        assert page.get_by_role("switch", name="Mute notifications").is_checked()

    def one_apply_for_the_mouse():
        page = fresh()
        go(page, "Glorious")
        assert page.get_by_role("button", name="Apply", exact=True).count() == 0
        page.get_by_label("Debounce (ms)").fill("8")
        page.get_by_role("button", name="Apply changes").click()
        page.get_by_role("button", name="Confirm", exact=True).click()
        # Only what changed is sent, and the confirmation doesn't come back.
        page.get_by_text("Mouse settings: Preview only, nothing sent: Debounce", exact=True).wait_for(timeout=3000)
        page.get_by_label("Debounce (ms)").fill("9")
        page.get_by_role("button", name="Apply changes").click()
        page.wait_for_timeout(300)
        assert page.get_by_role("dialog").count() == 0
        page.get_by_role("button", name="Send all again").click(timeout=3000)
        page.get_by_text("nothing sent: everything", exact=False).wait_for(timeout=3000)

    # Saving takes a moment in the real app: disk, tray menu, then a fresh read.
    slow_save = {"demo.config = copy({": "await new Promise((r) => setTimeout(r, 500)); demo.config = copy({"}

    def quick_changes_all_survive():
        page = fresh("/src/api.js", slow_save)
        go(page, "Settings")
        page.get_by_label("Low battery (%)").fill("25")
        page.get_by_label("Low battery (%)").blur()
        page.get_by_role("switch", name="Mute notifications").dispatch_event("click")
        page.get_by_role("switch", name="Launch at Windows startup").dispatch_event("click")
        page.wait_for_timeout(2500)
        assert page.get_by_label("Low battery (%)").input_value() == "25"
        assert page.get_by_role("switch", name="Mute notifications").is_checked()
        assert page.get_by_role("switch", name="Launch at Windows startup").is_checked()

    def saving_leaves_other_fields_alone():
        page = fresh("/src/api.js", slow_save)
        go(page, "Settings")
        page.get_by_label("Low battery (%)").fill("25")
        page.get_by_label("Critical (%)").fill("12")
        page.wait_for_timeout(700)  # the first save comes back while this one is unsaved
        assert page.get_by_label("Critical (%)").input_value() == "12"
        page.wait_for_timeout(2000)
        go(page, "Overview")
        go(page, "Settings")
        assert page.get_by_label("Critical (%)").input_value() == "12"

    def double_click_sends_once():
        page = fresh()
        page.evaluate("localStorage.setItem('mouseWrites', 'ok')")
        go(page, "Glorious")
        page.get_by_label("Debounce (ms)").fill("8")
        page.get_by_role("button", name="Apply changes").dblclick()
        page.wait_for_timeout(300)
        go(page, "Activity")
        page.get_by_text("Everything", exact=True).click()
        assert page.get_by_text("Preview only, nothing sent: Debounce", exact=True).count() == 1
        assert page.get_by_text("nothing sent: everything", exact=False).count() == 0

    def undo_outlasts_other_messages():
        page = fresh()
        go(page, "Profiles")
        page.get_by_label("Profile name").fill("Desk")
        page.get_by_role("button", name="Add profile").click()
        page.get_by_role("button", name="Delete Desk").click()
        page.get_by_role("button", name="Undo").wait_for(timeout=3000)
        page.evaluate("dispatchEvent(new CustomEvent('hub-preview-result', { detail: { title: 'Mouse sync', text: 'Mouse sync: Sent.' } }))")
        page.wait_for_timeout(300)
        page.get_by_role("button", name="Undo").click(timeout=3000)
        page.get_by_role("button", name="Delete Desk").wait_for(timeout=3000)

    def messages_dont_move_the_page():
        page = fresh()
        top = lambda: page.locator("h1").bounding_box()["y"]
        before = top()
        page.get_by_role("button", name="Refresh").click()
        page.get_by_text("Refresh requested").wait_for(timeout=3000)
        assert top() == before
        page.get_by_text("Refresh requested").wait_for(state="hidden", timeout=10000)

    def profiles_rename_and_undo():
        page = fresh()
        go(page, "Profiles")
        page.get_by_label("Profile name").fill("Desk")
        page.get_by_role("button", name="Add profile").click()
        page.get_by_role("button", name="Rename Desk").click()
        name = page.get_by_label("New name for Desk")
        name.fill("Main")
        name.press("Enter")
        page.get_by_text("You already have a profile with this name").wait_for(timeout=3000)
        name.fill("Night desk")
        name.press("Enter")
        page.get_by_role("button", name="Delete Night desk").click()
        assert page.get_by_role("button", name="Delete Night desk").count() == 0
        page.get_by_role("button", name="Undo").click()
        page.get_by_role("button", name="Delete Night desk").wait_for(timeout=3000)
        go(page, "Overview")
        page.get_by_role("main").get_by_text("Night desk").first.wait_for(timeout=3000)
        assert page.get_by_role("button", name="Rename Main").count() == 0

    def activity_shows_alerts_first():
        page = fresh()
        go(page, "Activity")
        log = page.get_by_role("main")
        log.get_by_text("18% left").wait_for(timeout=3000)
        assert log.get_by_text("Mouse settings").count() == 0
        log.get_by_text("Everything", exact=True).click()
        log.get_by_text("Mouse settings").wait_for(timeout=3000)

    def every_light_has_a_tab():
        page = fresh()
        go(page, "Lighting")
        tabs = page.get_by_role("tab")
        assert tabs.all_inner_texts() == ["Sync", "Keyboard", "Mouse", "Motherboard", "Graphics card", "RAM", "Other devices"], tabs.all_inner_texts()
        page.get_by_role("tab", name="Keyboard").click()
        page.get_by_role("button", name="Save to profile 1").wait_for(timeout=3000)
        page.get_by_role("tab", name="Mouse").click()
        page.get_by_role("button", name="Apply mouse lighting").wait_for(timeout=3000)
        go(page, "Glorious")
        page.get_by_role("button", name="Apply mouse lighting").wait_for(timeout=3000)
        go(page, "HyperX")
        page.get_by_role("button", name="Save to profile 1").wait_for(timeout=3000)
        go(page, "Overview")
        page.get_by_role("button", name="Graphics card").click()
        page.get_by_role("tab", name="Graphics card", selected=True).wait_for(timeout=3000)

    # A PC without the owner's keyboard, motherboard and graphics card.
    others = {
        f'present: true,\n      status: "{status}",\n      model: models.{part}': f'present: false, status: "{status}"'
        for part, status in [("keyboard", "Wired USB • no battery"), ("board", "On"), ("gpu", "On")]
    }

    def missing_hardware_is_hidden():
        page = fresh("/src/api.js", others)
        page.get_by_role("heading", name="Barracuda X").wait_for(timeout=3000)
        assert page.get_by_text("Alloy Origins").count() == 0
        assert page.get_by_text("Lights inside your PC").count() == 0
        go(page, "Lighting")
        assert page.get_by_role("tab").all_inner_texts() == ["Sync", "Mouse", "Other devices"]
        assert page.get_by_role("switch").count() == 1
        page.get_by_role("button", name="Sync all", exact=True).click()
        apply_lights(page, asks=True)
        assert page.get_by_role("button", name="Sync all", exact=True).is_disabled()

    def unplugged_hardware_stays():
        page = fresh()
        page.get_by_role("heading", name="Alloy Origins Core").wait_for(timeout=3000)

        def unplug(route):
            body = route.fetch().text()
            for old, new in others.items():
                assert old in body, old
                body = body.replace(old, new)
            route.fulfill(body=body, content_type="text/javascript")

        page.route("**/src/api.js*", unplug)
        page.reload(wait_until="networkidle")
        page.get_by_role("heading", name="Alloy Origins Core").wait_for(timeout=3000)
        page.get_by_text("Not detected").first.wait_for(timeout=3000)

    def a_pc_with_nothing_supported():
        page = fresh("/src/api.js", {"present: true": "present: false"})
        page.get_by_text("No supported devices found").wait_for(timeout=3000)
        page.get_by_role("button", name="See the list").wait_for(timeout=3000)
        go(page, "Lighting")
        # Devices without a page of their own have lights too, and once on they can be synced.
        assert page.get_by_role("tab").all_inner_texts() == ["Other devices"]
        page.get_by_role("switch", name="Control these lights").dispatch_event("click")
        apply_lights(page, asks=True)
        page.get_by_role("tab", name="Sync").click(timeout=3000)
        page.get_by_role("switch", name="Sync Corsair M65 RGB ULTRA", exact=True).wait_for(state="attached", timeout=3000)

    def a_headset_alone_has_no_lights():
        page = fresh("/src/api.js", {**others, "model: models.mouse,\n      present: true": "present: false"})
        page.get_by_role("heading", name="Barracuda X").wait_for(timeout=3000)
        go(page, "Lighting")
        assert page.get_by_role("tab").all_inner_texts() == ["Other devices"]

    def lights_off_everywhere():
        page = fresh()
        page.get_by_role("button", name="All lights off").click()
        page.get_by_text("lights are off.").wait_for(timeout=3000)
        # It says which lights it can't turn off yet.
        page.get_by_text("still on: motherboard, graphics card, mouse", exact=False).wait_for(timeout=3000)
        go(page, "Glorious")
        page.get_by_text("lights are off.").wait_for(timeout=3000)
        assert page.get_by_role("button", name="Apply mouse lighting").is_disabled()
        page.get_by_role("button", name="Turn lights on").first.click()
        page.get_by_text("lights are off.").wait_for(state="hidden", timeout=3000)
        assert page.get_by_role("button", name="Apply mouse lighting").is_enabled()

    def profiles_hold_everything():
        page = fresh()
        page.evaluate("localStorage.setItem('mouseWrites', 'ok')")
        go(page, "Glorious")
        page.get_by_label("Debounce (ms)").fill("3")
        page.get_by_role("button", name="Apply changes").click()
        page.get_by_role("button", name="Send all again").wait_for(timeout=3000)
        go(page, "Profiles")
        page.get_by_label("Profile name").fill("Desk")
        page.get_by_role("button", name="Add profile").click()
        page.get_by_role("button", name="Rename Desk").wait_for(timeout=3000)
        go(page, "Glorious")
        page.get_by_label("Debounce (ms)").fill("9")
        page.get_by_role("button", name="Apply changes").click()
        page.get_by_role("button", name="Send all again").wait_for(timeout=3000)
        go(page, "Lighting")
        page.get_by_role("tab", name="Graphics card").click()
        page.get_by_role("switch", name="Control graphics card lights").dispatch_event("click")
        synced = page.get_by_role("switch", name="Sync Graphics card with keyboard")
        synced.wait_for(state="attached", timeout=3000)
        assert synced.is_checked()
        synced.dispatch_event("click")
        apply_lights(page, asks=True)

        def seen(profile):
            go(page, "Profiles")
            page.get_by_role("main").get_by_role("button", name=profile).first.click()
            page.get_by_text(f"{profile} profile on").wait_for(timeout=3000)
            go(page, "Glorious")
            debounce = page.get_by_label("Debounce (ms)").input_value()
            go(page, "Lighting")
            page.get_by_role("tab", name="Graphics card").click()
            return debounce, synced.is_checked()

        assert seen("Main") == ("3", True)
        assert seen("Desk") == ("9", False)

    def other_devices():
        page = fresh()
        go(page, "Lighting")
        page.get_by_role("tab", name="Other devices").click()
        # What is plugged in shows before anything is controlled.
        page.get_by_text("ASUS ROG Strix Scope", exact=False).wait_for(timeout=3000)
        page.get_by_role("switch", name="Control these lights").dispatch_event("click")
        apply_lights(page, asks=True)
        page.get_by_role("button", name="ASUS ROG Strix Scope").click(timeout=3000)
        page.get_by_role("switch", name="Sync ASUS ROG Strix Scope with keyboard").dispatch_event("click")
        page.get_by_role("button", name="ASUS ROG Strix Scope Static").wait_for(timeout=3000)
        page.get_by_role("button", name="Corsair M65 RGB ULTRA Synced").wait_for(timeout=3000)
        # One the app has to leave alone says why.
        page.get_by_text("Paused: SteelSeries GG is running").wait_for(timeout=3000)
        assert page.get_by_role("button", name="SteelSeries Rival 3").count() == 0
        page.get_by_role("tab", name="Sync").click()
        assert not page.get_by_role("switch", name="Sync ASUS ROG Strix Scope", exact=True).is_checked()
        page.get_by_role("button", name="Sync all", exact=True).click()
        apply_lights(page, asks=True)
        assert page.get_by_role("switch", name="Sync ASUS ROG Strix Scope", exact=True).is_checked()

    def a_mouse_with_only_lights_and_battery():
        page = fresh("/src/api.js", {"model: models.mouse": "model: { brand: 'Razer', name: 'Viper Ultimate', battery: true, full: false, zones: [] }"})
        page.get_by_role("heading", name="Viper Ultimate").wait_for(timeout=3000)
        page.get_by_role("main").get_by_text("72%").first.wait_for(timeout=3000)
        go(page, "Razer Viper Ultimate")
        page.get_by_text("stays in the maker's own app", exact=False).wait_for(timeout=3000)
        assert page.get_by_role("button", name="Send all again").count() == 0
        assert page.get_by_text("Connection").count() == 0
        go(page, "Lighting")
        assert page.get_by_role("tab").all_inner_texts() == ["Sync", "Keyboard", "Motherboard", "Graphics card", "RAM", "Other devices"]
        assert page.get_by_role("switch", name="Sync Mouse").count() == 0

    def a_board_that_has_not_answered_yet():
        page = fresh("/src/api.js", {"model: models.board": "model: { ...models.board, zones: [] }", "...defaultConfig, check_updates: true": "...defaultConfig, board_rgb: true"})
        go(page, "Lighting")
        page.get_by_role("tab", name="Motherboard").click()
        page.get_by_role("switch", name="Control motherboard lights").wait_for(state="attached", timeout=3000)

    def hardware_remembered_by_an_older_version():
        page = browser.new_context().new_page()
        page.add_init_script("localStorage.setItem('parts', JSON.stringify({ mouse: 'Model D Wireless', board: 'X' }))")
        page.goto("http://127.0.0.1:1420/", wait_until="networkidle")
        page.get_by_role("heading", name="Model D Wireless").wait_for(timeout=3000)

    def window_buttons_share_the_header():
        demo = fresh().evaluate("import('/src/api.js').then((m) => m.api.dashboard())")
        page = browser.new_context(viewport={"width": 1280, "height": 900}).new_page()
        # Stands in for the desktop window, which has no title bar of its own.
        page.add_init_script(f"""
            window.isTauri = true;
            window.calls = [];
            window.__TAURI_INTERNALS__ = {{
                metadata: {{ currentWindow: {{ label: "main" }}, currentWebview: {{ label: "main" }} }},
                transformCallback: () => 1,
                invoke: async (command) => {{
                    window.calls.push(command);
                    if (command === "dashboard") return {json.dumps(demo)};
                    if (command === "fans") return {{ cards: [], running: false }};
                    return command.endsWith("is_maximized") ? false : [];
                }},
            }};
        """)
        page.goto("http://127.0.0.1:1420/", wait_until="networkidle")
        for width in [1280, 900, 1920]:
            page.set_viewport_size({"width": width, "height": 700})
            title = page.get_by_role("heading", level=1)
            refresh = page.get_by_role("button", name="Refresh").bounding_box()
            minimize = page.get_by_role("button", name="Minimize").bounding_box()
            close = page.get_by_role("button", name="Close to tray").bounding_box()
            middle = refresh["y"] + refresh["height"] / 2
            assert abs(minimize["y"] + minimize["height"] / 2 - middle) < 2, (width, minimize, refresh)
            assert refresh["x"] + refresh["width"] <= minimize["x"], (width, minimize, refresh)
            # In the corner, so it's easy to hit in a maximized window.
            assert close["y"] == 0 and close["x"] + close["width"] == width, (width, close)
            assert title.evaluate("e => e.scrollWidth <= e.clientWidth"), width
        # The longest name fits in the smallest window.
        page.set_viewport_size({"width": 900, "height": 680})
        go(page, "HyperX")
        assert title.evaluate("e => e.scrollWidth <= e.clientWidth")
        # The device's card stays right under the header while its settings scroll.
        page.set_viewport_size({"width": 1280, "height": 700})
        go(page, "Glorious")
        page.get_by_role("button", name="Apply mouse lighting").scroll_into_view_if_needed()
        card = page.locator("main [role=img]").first.locator("..")
        assert 60 <= card.bounding_box()["y"] <= 76, card.bounding_box()
        # The header drags the window.
        assert page.evaluate("document.elementFromPoint(600, 5).hasAttribute('data-tauri-drag-region')")
        page.get_by_role("button", name="Minimize").click()
        assert "plugin:window|minimize" in page.evaluate("window.calls")

    latest = "Promise.resolve(`v${version}`)"

    def update_notice():
        page = fresh()
        assert page.get_by_role("button", name="Get version").count() == 0
        go(page, "Settings")
        page.get_by_text("You have the newest version", exact=False).wait_for(timeout=3000)
        page = fresh("/src/api.js", {latest: "Promise.resolve('v0.99.0')"})
        page.get_by_role("button", name="Get version 0.99.0").wait_for(timeout=3000)
        # Offline, or GitHub answers something else.
        for bad in ["Promise.reject(new Error('offline'))", "Promise.resolve(undefined)", "Promise.resolve('v0.3.9')"]:
            page = fresh("/src/api.js", {latest: bad})
            page.wait_for_timeout(200)
            assert page.get_by_role("button", name="Get version").count() == 0
            assert page.get_by_role("alert").count() == 0

    def updates_can_be_turned_off():
        page = fresh("/src/api.js", {latest: "(window.asked = true, Promise.resolve('v9.0.0'))", "check_updates: true": "check_updates: false"})
        page.wait_for_timeout(300)
        assert page.evaluate("window.asked") is None

    def backup_and_restore():
        page = fresh()
        go(page, "Settings")
        page.get_by_label("Low battery (%)").fill("33")
        page.get_by_label("Low battery (%)").blur()
        page.get_by_text("Settings saved").wait_for(timeout=3000)
        with page.expect_download() as download:
            page.get_by_role("button", name="Save a backup").click()
        backup = download.value.path().read_bytes()
        assert json.loads(backup)["settings"]["low"] == 33
        page.get_by_label("Low battery (%)").fill("40")
        page.get_by_label("Low battery (%)").blur()
        page.wait_for_timeout(300)

        def restore(data):
            page.locator("input[type=file]").set_input_files({"name": "x.json", "mimeType": "application/json", "buffer": data})

        for bad in [b"{", b"[]", b'{"low": 5}', b'{"app": "Peripheral Hub"}']:
            restore(bad)
            page.get_by_text("isn't a Peripheral Hub backup").wait_for(timeout=3000)
            page.get_by_role("button", name="Dismiss").click()
        restore(backup)
        page.get_by_role("button", name="Confirm", exact=True).click()
        page.get_by_text("Backup restored").wait_for(timeout=3000)
        assert page.get_by_label("Low battery (%)").input_value() == "33"

    def shortcuts_are_recorded():
        page = fresh()
        go(page, "Settings")
        lights = page.get_by_role("button", name="All lights on or off: ")
        lights.click()
        page.keyboard.press("l")
        page.get_by_text("Include Ctrl or Alt").wait_for(timeout=3000)
        page.keyboard.press("Control+Alt+l")
        page.get_by_text("Ctrl + Alt + L", exact=True).wait_for(timeout=3000)
        page.get_by_role("button", name="Next profile: ").click()
        page.keyboard.press("Control+Alt+l")
        page.get_by_text("Already used for All lights on or off").wait_for(timeout=3000)
        page.keyboard.press("Control+Shift+ArrowRight")
        page.get_by_text("Ctrl + Shift + Arrow Right", exact=True).wait_for(timeout=3000)
        page.get_by_role("button", name="Remove keys for All lights on or off").click()
        page.get_by_text("Ctrl + Alt + L", exact=True).wait_for(state="hidden", timeout=3000)
        go(page, "Overview")
        go(page, "Settings")
        page.get_by_text("Ctrl + Shift + Arrow Right", exact=True).wait_for(timeout=3000)

    def only_the_zones_the_board_has():
        page = fresh("/src/api.js", {"...defaultConfig, check_updates: true": "...defaultConfig, board_rgb: true"})
        go(page, "Lighting")
        page.get_by_role("switch", name="Sync RGB strip header").wait_for(state="attached", timeout=3000)
        page.get_by_role("tab", name="Motherboard").click()
        page.get_by_role("button", name="RGB strip header").wait_for(timeout=3000)
        # The settings hold more zones than this board has.
        page.get_by_role("button", name="I/O cover").wait_for(timeout=3000)
        assert page.get_by_role("main").get_by_role("button", name="Synced").count() == 6

    def a_card_that_saves_plays_its_own_effects():
        page = fresh("/src/api.js", {
            'gpu: { brand: "Gigabyte", name: "RTX 3070 Eagle OC" }':
            'gpu: { brand: "Zotac", name: "RTX 3090 Trinity", effects: ["off", "static", "breathing", "spectrum"] }'
        })
        go(page, "Lighting")
        page.get_by_text("Plays its closest effect by itself").wait_for()
        page.get_by_role("tab", name="Graphics card").click()
        page.get_by_text("keeps every change in its own memory", exact=False).wait_for()
        page.get_by_role("switch", name="Control graphics card lights").dispatch_event("click")
        page.get_by_role("button", name="Apply lighting").click()
        page.get_by_text("keeps each new look in its own memory", exact=False).wait_for()
        page.get_by_role("button", name="Confirm", exact=True).click()
        page.get_by_role("textbox", name="Effect").click()
        assert page.get_by_role("option").all_inner_texts() == ["Off", "Static", "Breathing", "Spectrum cycle"]
        # Other cards have them all.
        page = fresh()
        go(page, "Lighting")
        page.get_by_role("tab", name="Graphics card").click()
        page.get_by_role("switch", name="Control graphics card lights").dispatch_event("click")
        page.get_by_role("button", name="Apply lighting").click()
        page.get_by_text("saves nothing to the card", exact=False).wait_for()
        page.get_by_role("button", name="Confirm", exact=True).click()
        page.get_by_role("textbox", name="Effect").click()
        assert page.get_by_role("option").count() == 6

    def the_hardware_report_is_copied():
        page = fresh()
        page.context.grant_permissions(["clipboard-read", "clipboard-write"])
        go(page, "Settings")
        shown = page.get_by_role("region", name="Hardware report")
        shown.get_by_text("Motherboard: ", exact=False).wait_for()
        page.get_by_role("button", name="Copy report").click()
        page.get_by_text("Report copied").wait_for()
        # Windows turns the line ends into its own.
        copied = page.evaluate("navigator.clipboard.readText()")
        assert copied.split() == shown.inner_text().split(), copied

    def a_synced_light_shows_what_it_plays():
        # One light can't show a wave, so it cycles through the wave's colors.
        for theirs, shown in [("Rainbow wave", "Spectrum cycle"), ("Confetti", "Spectrum cycle"), ("Swipe", "Breathing"), ("Per-key", "Static")]:
            page = fresh()
            go(page, "Lighting")
            page.get_by_role("textbox", name="Effect").click()
            page.get_by_role("option", name=theirs, exact=True).click()
            page.wait_for_timeout(300)
            page.get_by_role("tab", name="Graphics card").click()
            page.get_by_role("switch", name="Control graphics card lights").dispatch_event("click")
            effect = page.get_by_role("textbox", name="Effect").input_value()
            assert effect == shown, f"{theirs}: {effect}"

    def another_model_of_the_same_kind():
        page = fresh("/src/api.js", {"Model D Wireless": "Model Z Test", "Addressable header 1": "Fan header", "RTX 3070 Eagle OC": "Card Z Test"})
        page.get_by_role("heading", name="Model Z Test").wait_for(timeout=3000)
        go(page, "Glorious Model Z Test")
        page.get_by_role("button", name="Send all again").wait_for(timeout=3000)
        go(page, "Lighting")
        page.get_by_role("switch", name="Sync Fan header").wait_for(state="attached", timeout=3000)
        page.get_by_role("tab", name="Graphics card").click()
        page.get_by_text("Card Z Test").first.wait_for(timeout=3000)

    # The settings as they are, whatever the page shows.
    def config(page):
        # By the address the page used, or it would be a second copy.
        return page.evaluate("""
            import(performance.getEntriesByType("resource").find((e) => e.name.includes("/src/api.js")).name)
                .then((m) => m.api.dashboard())
                .then((d) => d.config)
        """)

    def apply_lights(page, asks=False):
        page.get_by_role("button", name="Apply lighting").click()
        if asks:
            page.get_by_role("button", name="Confirm", exact=True).click()
        page.get_by_text("Lighting applied").wait_for(timeout=3000)

    def pick_effect(page, name):
        page.get_by_role("textbox", name="Effect").click()
        page.get_by_role("option", name=name, exact=True).click()

    def lights_wait_for_apply():
        page = fresh()
        go(page, "Lighting")
        apply = page.get_by_role("button", name="Apply lighting")
        assert apply.is_disabled()
        pick_effect(page, "Breathing")
        page.get_by_role("switch", name="Sync Keyboard").dispatch_event("click")
        page.wait_for_timeout(200)
        assert (config(page)["kb_effect"], config(page)["keyboard_rgb"]) == ("static", False)
        # It waits on the other pages too.
        go(page, "Overview")
        go(page, "HyperX")
        assert page.get_by_role("textbox", name="Effect").input_value() == "Breathing"
        # Not saved on the keyboard before it's applied.
        assert page.get_by_role("button", name="Save to profile 1").is_disabled()
        apply.click()
        page.get_by_role("button", name="Cancel").click()
        page.wait_for_timeout(200)
        assert config(page)["kb_effect"] == "static"
        assert page.get_by_role("textbox", name="Effect").input_value() == "Breathing"
        apply_lights(page, asks=True)
        assert (config(page)["kb_effect"], config(page)["keyboard_rgb"]) == ("breathing", True)
        assert apply.is_disabled()
        assert page.get_by_role("button", name="Save to profile 1").is_enabled()

    def lights_can_be_discarded_and_reset():
        page = fresh("/src/devices.js", {'kb_effect: "static"': 'kb_effect: "wave"'})
        go(page, "Lighting")
        pick_effect(page, "Sun")
        page.get_by_role("button", name="Discard").click()
        assert page.get_by_role("textbox", name="Effect").input_value() == "Rainbow wave"
        assert page.get_by_role("button", name="Apply lighting").is_disabled()
        page = fresh("/src/api.js", {"...defaultConfig, check_updates: true": "...defaultConfig, color: 'FF0000', kb_effect: 'perkey', keys: { 18: '00FF00' }, gpu_rgb: true, gpu: { sync: false, effect: 'sun', color: '0000FF', brightness: 10, speed: 10 }"})
        go(page, "Lighting")
        page.get_by_role("tab", name="Graphics card").click()
        page.get_by_role("button", name="Reset lighting").click()
        assert page.get_by_role("switch", name="Sync Graphics card with keyboard").is_checked()
        assert config(page)["gpu"]["effect"] == "sun"
        apply_lights(page)
        # Only this tab's light.
        now = config(page)
        assert (now["gpu"]["sync"], now["color"], now["keys"]) == (True, "FF0000", {"18": "00FF00"})
        page.get_by_role("tab", name="Keyboard").click()
        page.get_by_role("button", name="Reset lighting").click()
        apply_lights(page)
        now = config(page)
        assert (now["kb_effect"], now["color"], now["keys"]) == ("static", "B9F77F", {})
        # Another profile brings its own look, so nothing is left to apply.
        pick_effect(page, "Sun")
        go(page, "Profiles")
        page.get_by_label("Profile name").fill("Desk")
        page.get_by_role("button", name="Add profile").click()
        page.get_by_text("Desk profile added", exact=True).wait_for()
        go(page, "Lighting")
        assert page.get_by_role("button", name="Apply lighting").is_disabled()

    def the_mouse_resets_too():
        page = fresh()
        page.evaluate("localStorage.setItem('mouseWrites', 'ok')")
        go(page, "Glorious")
        page.get_by_label("Debounce (ms)").fill("8")
        page.get_by_role("button", name="Apply changes").click()
        page.get_by_role("button", name="Send all again").wait_for(timeout=3000)
        page.get_by_role("button", name="Reset mouse settings").click()
        assert page.get_by_label("Debounce (ms)").input_value() == "0"
        assert {"Debounce": 8} in config(page)["mouse"]
        page.get_by_role("button", name="Apply changes").click()
        page.get_by_role("button", name="Send all again").wait_for(timeout=3000)
        assert {"Debounce": 0} in config(page)["mouse"]
        pick_effect(page, "Rave")
        page.get_by_role("button", name="Reset mouse lighting").click()
        assert page.get_by_role("textbox", name="Effect").input_value() == "Solid"
        # Following the keyboard waits for its button too.
        page.get_by_role("switch", name="Sync with keyboard").dispatch_event("click")
        assert config(page)["sync_mouse"] is False
        page.get_by_role("button", name="Apply mouse lighting").click()
        page.get_by_role("button", name="Confirm", exact=True).click()
        page.get_by_text("Mouse synced").wait_for(timeout=3000)
        assert config(page)["sync_mouse"] is True

    def headset_settings_go_out_together():
        controls = [
            {"id": "sidetone", "options": list(range(11)), "bands": [], "value": [5]},
            {"id": "voice", "options": [0, 1], "bands": [], "value": [0]},
            {"id": "off", "options": [0, 10, 20, 30], "bands": [], "value": [30]},
            {"id": "eq", "options": list(range(-20, 21)), "bands": [32, 64, 125], "value": [3, 0, 1]},
        ]
        count = {"c.value = value;": "c.value = value; (window.sent ??= []).push([setting, value]);"}
        page = fresh("/src/api.js", {**headset_with(controls), **count})
        page.evaluate("localStorage.setItem('headsetWrites', 'ok')")
        go(page, "Razer")
        apply = page.get_by_role("button", name="Apply headset settings")
        assert apply.is_disabled()
        page.get_by_role("slider", name="Hear your own voice").press("ArrowRight")
        page.get_by_role("switch", name="Voice prompts").dispatch_event("click")
        page.wait_for_timeout(300)
        assert page.evaluate("window.sent") is None
        apply.click()
        page.wait_for_timeout(300)
        assert page.evaluate("window.sent") == [["sidetone", [6]], ["voice", [1]]]
        assert apply.is_disabled()
        # Defaults the headset has: it turns off after 10 or 20 minutes, not 15.
        page.get_by_role("button", name="Reset headset settings").click()
        assert page.get_by_role("textbox", name="Turn off when idle").input_value() == "10 minutes"
        apply.click()
        page.wait_for_timeout(300)
        assert page.evaluate("window.sent.slice(2)") == [["sidetone", [0]], ["off", [10]]]
        assert page.get_by_role("button", name="Apply equalizer").is_disabled()
        page.get_by_role("button", name="Reset equalizer").click()
        assert page.get_by_role("slider", name="32 Hz").input_value() == "0"
        page.get_by_role("button", name="Apply equalizer").click()
        page.wait_for_timeout(300)
        assert page.evaluate("window.sent.slice(4)") == [["eq", [0, 0, 0]]]

    def one_refusal_is_not_hidden_by_the_rest():
        controls = [
            {"id": "limiter", "options": [0, 1], "bands": [], "value": [0]},
            {"id": "voice", "options": [0, 1], "bands": [], "value": [0]},
        ]
        refuse = {"c.value = value;": "if (setting === 'limiter') return void window.dispatchEvent(new CustomEvent('hub-preview-result', { detail: { title: 'Headset settings', text: 'Headset settings: refused', error: true } })); c.value = value;"}
        page = fresh("/src/api.js", {**headset_with(controls), **refuse})
        page.evaluate("localStorage.setItem('headsetWrites', 'ok')")
        go(page, "Razer")
        for name in ["Volume limiter", "Voice prompts"]:
            page.get_by_role("switch", name=name).dispatch_event("click")
        page.get_by_role("button", name="Apply headset settings").click()
        page.wait_for_timeout(400)
        page.get_by_role("alert").get_by_text("refused").wait_for(timeout=3000)
        assert not page.get_by_role("switch", name="Volume limiter").is_checked()
        assert page.get_by_role("switch", name="Voice prompts").is_checked()

    # A headset in place of the preview's own.
    def headset_with(controls, more=""):
        return {
            "hours: 50,\n    full: true": "hours: 50,\n    battery: true",
            "percent: 38,": f"percent: 38, {more} controls: {json.dumps(controls)},",
        }

    def headset_settings_are_those_it_has():
        flat = {"id": "eq", "options": list(range(-20, 21)), "bands": [32, 64, 125, 250, 500, 1000, 2000, 4000, 8000, 16000], "value": []}
        controls = [
            {"id": "noise", "options": [0, 1, 2], "bands": [], "value": [1]},
            {"id": "sidetone", "options": list(range(11)), "bands": [], "value": [5]},
            {"id": "mic_noise", "options": [0, 1, 2, 3], "bands": [], "value": []},
            {"id": "limiter", "options": [0, 1], "bands": [], "value": [1]},
            {"id": "off", "options": [0, 5, 10], "bands": [], "value": [25]},
            flat,
        ]
        page = fresh("/src/api.js", headset_with(controls))
        go(page, "Razer")
        noise = page.get_by_role("textbox", name="Noise cancelling")
        assert noise.input_value() == "Transparency"
        # Set in the maker's app to something the list doesn't offer.
        assert page.get_by_role("textbox", name="Turn off when idle").input_value() == "25 minutes"
        page.get_by_text("50%").wait_for(timeout=3000)
        assert page.get_by_role("switch", name="Volume limiter").is_checked()
        assert page.get_by_role("textbox", name="Microphone noise reduction").input_value() == ""
        assert page.get_by_text("Bluetooth").count() == 0
        # Cancelling the question keeps the choice. It's asked once.
        apply = page.get_by_role("button", name="Apply headset settings")
        noise.click()
        page.get_by_role("option", name="On", exact=True).click()
        apply.click()
        page.get_by_role("button", name="Cancel").click()
        page.wait_for_timeout(200)
        assert noise.input_value() == "On"
        apply.click()
        page.get_by_role("button", name="Confirm", exact=True).click()
        page.get_by_text("Headset settings: Preview only", exact=False).wait_for(timeout=3000)
        page.get_by_role("dialog").wait_for(state="hidden")
        assert noise.input_value() == "On"
        page.get_by_role("slider", name="Hear your own voice").press("ArrowRight")
        page.get_by_text("60%").wait_for(timeout=3000)
        apply.click()
        page.wait_for_timeout(300)
        assert page.get_by_role("dialog").count() == 0
        # The equalizer goes out as a whole.
        page.get_by_role("textbox", name="Equalizer preset").click()
        page.get_by_role("option", name="Bass").click()
        assert page.get_by_role("slider", name="32 Hz").input_value() == "7"
        page.get_by_role("slider", name="32 Hz").press("ArrowUp")
        assert page.get_by_role("textbox", name="Equalizer preset").input_value() == "Custom"
        page.get_by_role("button", name="Apply equalizer").click()
        page.wait_for_timeout(300)
        go(page, "Overview")
        go(page, "Razer")
        assert page.get_by_role("slider", name="32 Hz").input_value() == "8"
        assert noise.input_value() == "On"

    # Another brand's mouse or keyboard in place of the preview's own, with the preview's settings.
    def with_settings(kind, name, more=None):
        model = json.dumps({"brand": "Razer", "name": name, "full": False, "tunes": True, "zones": []})
        page = fresh("/src/api.js", {f"model: models.{kind}": f"model: {model}", **(more or {})})
        go(page, f"Razer {name}")
        return page

    def told(page, keyboard):
        return page.evaluate("""
            (keyboard) => import(performance.getEntriesByType("resource").find((e) => e.name.includes("/src/api.js")).name)
                .then((m) => m.api.tune(keyboard))
        """, keyboard)

    def pick(page, name, option):
        page.get_by_role("textbox", name=name).click()
        page.get_by_role("option", name=option, exact=True).click()

    def another_mouse_has_its_settings():
        page = with_settings("mouse", "Test Mouse")
        first = page.get_by_label("Stage 1", exact=True)
        assert first.input_value() == "400"
        apply = page.get_by_role("button", name="Apply mouse settings")
        assert apply.is_disabled()
        first.fill("425")
        # It counts in steps of 50.
        assert apply.is_disabled()
        first.fill("450")
        page.get_by_role("button", name="Add stage").click()
        pick(page, "Polling rate", "500 Hz")
        pick(page, "Back button", "Key: A")
        assert told(page, False)["dpi"]["stages"] == [400, 800, 1600]
        apply.click()
        page.get_by_role("button", name="Confirm", exact=True).click()
        page.get_by_text("Settings sent", exact=True).wait_for(timeout=3000)
        now = told(page, False)
        assert now["dpi"]["stages"] == [450, 800, 1600, 3200]
        assert [k["value"] for k in now["knobs"]] == [500, 5]
        assert [b["does"] for b in now["buttons"]] == [1, 0x104, 6]
        assert apply.is_disabled()
        # Reset only fills in, and Discard takes it back.
        page.get_by_role("button", name="Reset mouse settings").click()
        assert first.input_value() == "400"
        page.get_by_role("button", name="Discard").click()
        assert first.input_value() == "450"
        page.get_by_role("button", name="Reset mouse settings").click()
        apply.click()
        page.wait_for_timeout(300)
        now = told(page, False)
        assert now["dpi"]["stages"] == [400, 800, 1600]
        assert [b["does"] for b in now["buttons"]] == [1, 4, 6]
        assert page.get_by_role("dialog").count() == 0

    def another_keyboard_changes_its_keys():
        page = with_settings("keyboard", "Test Board")
        pick(page, "Key to change", "Caps Lock")
        pick(page, "What it does", "Left Ctrl")
        page.get_by_text("Caps Lock is now Left Ctrl").wait_for(timeout=3000)
        page.get_by_role("button", name="Apply keyboard settings").click()
        page.get_by_role("button", name="Confirm", exact=True).click()
        page.get_by_text("Settings sent", exact=True).wait_for(timeout=3000)
        assert told(page, True)["buttons"][0]["does"] == 0x1E0
        # It's still called what it was.
        go(page, "Overview")
        go(page, "Razer Test Board")
        page.get_by_text("Caps Lock is now Left Ctrl").wait_for(timeout=3000)

    def a_mouse_that_sleeps_can_be_asked_again():
        asleep = {"tune: async (keyboard, change) => {": "tune: async (keyboard, change) => { if (!window.awake) throw new Error('It is asleep.');"}
        page = with_settings("mouse", "Test Mouse", asleep)
        page.get_by_text("It is asleep.").wait_for(timeout=3000)
        page.evaluate("window.awake = true")
        page.get_by_role("button", name="Try again").click()
        first = page.get_by_label("Stage 1", exact=True)
        first.fill("500")
        # What was chosen isn't lost when it falls asleep before it's sent.
        page.evaluate("window.awake = false; localStorage.setItem('tuneWrites', 'ok')")
        page.get_by_role("button", name="Apply mouse settings").click()
        page.get_by_role("alert").get_by_text("It is asleep.").wait_for(timeout=3000)
        assert first.input_value() == "500"

    def a_mouse_that_cant_tell_gets_all_defaults():
        page = with_settings("mouse", "Test Mouse", {"silent: false": "silent: true"})
        page.get_by_text("can't report its settings", exact=False).wait_for(timeout=3000)
        apply = page.get_by_role("button", name="Apply mouse settings")
        assert apply.is_disabled()
        # Even if they look the same, the mouse may have others.
        page.get_by_role("button", name="Reset mouse settings").click()
        assert apply.is_enabled()

    def a_setting_says_what_else_it_does():
        controls = [
            {"id": "sidetone", "options": list(range(11)), "bands": [], "value": [5], "note": "Test: turns something off."},
            {"id": "limiter", "options": [0, 1], "bands": [], "value": [1], "note": "Test: switch note."},
            {"id": "eq", "options": list(range(-24, 25, 2)), "bands": [80, 240, 750, 2200, 6600], "value": [0, 2, 4, 0, -2], "note": "Test: needs 7.1."},
        ]
        page = fresh("/src/api.js", headset_with(controls))
        go(page, "Razer")
        page.get_by_text("Plays your microphone in the headset (sidetone). Test: turns something off.").wait_for(timeout=3000)
        page.get_by_text("Keeps loud sounds down. Test: switch note.").wait_for(timeout=3000)
        page.get_by_text("Test: needs 7.1.").wait_for(timeout=3000)
        assert page.get_by_role("slider", name="240 Hz").input_value() == "2"

    def barracuda_settings():
        page = fresh()
        go(page, "Razer")
        sound = page.get_by_role("textbox", name="Sound", exact=True)
        assert sound.input_value() == "Game"
        assert page.get_by_role("textbox", name="Turn off when idle").input_value() == "15 minutes"
        assert page.get_by_role("switch", name="Do not disturb").count() == 1
        assert page.get_by_role("switch", name="Experimental active queries").count() == 1
        sound.click()
        assert page.get_by_role("option").all_inner_texts() == ["Flat", "Game", "Music", "Movie", "Custom"]
        page.get_by_role("option", name="Movie").click()
        page.get_by_role("button", name="Apply headset settings").click()
        page.get_by_role("button", name="Confirm", exact=True).click()
        page.get_by_text("Headset settings: Preview only", exact=False).wait_for(timeout=3000)
        assert sound.input_value() == "Movie"
        # Its bands go in whole steps, and only "Flat" is made for them.
        band = page.get_by_role("slider", name="31 Hz")
        assert (band.get_attribute("min"), band.get_attribute("max"), band.get_attribute("step")) == ("-10", "10", "2")
        page.get_by_role("textbox", name="Equalizer preset").click()
        assert page.get_by_role("option", name="Bass").count() == 0

    def headset_settings_wait_for_the_makers_app():
        controls = [{"id": "limiter", "options": [0, 1], "bands": [], "value": [1]}]
        page = fresh("/src/api.js", headset_with(controls, "paused: 'Test app',"))
        go(page, "Razer")
        page.get_by_text("Close Test app to change these.").wait_for(timeout=3000)
        assert page.get_by_role("switch", name="Volume limiter").is_disabled()
        # One without any only says where its settings are.
        page = fresh("/src/api.js", headset_with([]))
        go(page, "Razer")
        page.get_by_text("stays in the maker's own app").wait_for(timeout=3000)
        assert page.get_by_role("switch", name="Volume limiter").count() == 0

    def a_refused_headset_setting_goes_back():
        controls = [{"id": "limiter", "options": [0, 1], "bands": [], "value": [0]}]
        swaps = {**headset_with(controls), "error: false": "error: true", "c.value = value": "c"}
        page = fresh("/src/api.js", swaps)
        go(page, "Razer")
        limiter = page.get_by_role("switch", name="Volume limiter")
        limiter.focus()
        limiter.press("Space")
        page.get_by_role("button", name="Apply headset settings").click()
        page.get_by_role("button", name="Confirm", exact=True).click()
        page.wait_for_timeout(500)
        assert not limiter.is_checked()

    def last_known_battery_is_shown():
        last = "headset_last: { time: now() - 7300, device: 'headset', percent: 49, cable: false }, mouse_est: 14.5"
        page = fresh("/src/api.js", {"percent: 38": "percent: null", "mouse_est: 14.5": last})
        page.get_by_text("Last known, 2 h ago").wait_for(timeout=3000)
        page.get_by_text("49%").wait_for(timeout=3000)
        go(page, "Razer")
        page.get_by_text("Last known, 2 h ago").wait_for(timeout=3000)

    def memory_lights_are_an_extra():
        page = fresh()
        go(page, "Lighting")
        page.get_by_role("tab", name="RAM").click()
        page.get_by_text("Kingston KF556C40-16", exact=False).wait_for(timeout=3000)
        page.get_by_role("switch", name="Control RAM lights").dispatch_event("click")
        # It says what it takes before anything happens.
        page.get_by_text("administrator", exact=False).wait_for(timeout=3000)
        page.get_by_role("button", name="Confirm", exact=True).click()
        page.get_by_text("RAM lighting on").wait_for(timeout=3000)
        page.get_by_role("switch", name="Sync RAM with keyboard").wait_for(state="attached", timeout=3000)
        page.get_by_role("tab", name="Sync").click()
        page.get_by_role("switch", name="Sync RAM", exact=True).wait_for(state="attached", timeout=3000)
        # Without the driver it can't be turned on.
        page = fresh("/src/api.js", {"driver: true": "driver: false"})
        go(page, "Lighting")
        page.get_by_role("tab", name="RAM").click()
        page.get_by_role("button", name="Get PawnIO").wait_for(timeout=3000)
        page.get_by_text("FACEIT", exact=False).wait_for(timeout=3000)
        assert page.get_by_role("switch", name="Control RAM lights").is_disabled()

    def fans_are_shown_and_controlled():
        page = fresh()
        go(page, "Fans")
        page.get_by_role("heading", name="NVIDIA GeForce RTX 3070").wait_for(timeout=3000)
        page.get_by_text("1,270 RPM").wait_for(timeout=3000)
        page.get_by_text("Stopped").wait_for(timeout=3000)
        # Nothing to set before it's on.
        assert page.get_by_role("slider").count() == 0
        page.get_by_role("switch", name="Control the fan speed").dispatch_event("click")
        page.get_by_role("dialog").get_by_text("Windows then asks", exact=False).wait_for(timeout=3000)
        page.get_by_role("button", name="Confirm", exact=True).click()
        page.get_by_text("Fan control on").wait_for(timeout=3000)
        assert page.get_by_role("slider").count() == 5
        # The speeds wait for Apply, and never go below what the card can do.
        apply = page.get_by_role("button", name="Apply fan speeds")
        assert apply.is_disabled()
        first = page.get_by_role("slider", name="At 40°C")
        first.focus()
        page.keyboard.press("Home")
        assert first.get_attribute("aria-valuenow") == "30"
        page.keyboard.press("End")
        page.get_by_text("One speed", exact=True).click()
        assert page.get_by_role("slider").count() == 1
        page.get_by_text("By temperature", exact=True).click()
        assert config(page)["fans"]["curve"][0] == 30
        apply.click()
        page.get_by_text("Settings saved").wait_for(timeout=3000)
        go(page, "Overview")
        go(page, "Fans")
        assert first.get_attribute("aria-valuenow") == "100"
        page.get_by_role("button", name="Reset fan speeds").click()
        assert first.get_attribute("aria-valuenow") == "30"
        assert config(page)["fans"]["curve"][0] == 100
        apply.click()
        page.wait_for_timeout(300)
        assert config(page)["fans"]["curve"] == [30, 35, 45, 65, 85] and config(page)["fans"]["on"]

    def fan_control_needs_windows_ok():
        # Declined: it's off again, and says why.
        page = fresh("/src/api.js", {"demoFans = true;": "throw new Error('Windows needs your OK');"})
        go(page, "Fans")
        control = page.get_by_role("switch", name="Control the fan speed")
        control.dispatch_event("click")
        page.get_by_role("button", name="Confirm", exact=True).click()
        page.get_by_text("Windows needs your OK").wait_for(timeout=3000)
        assert not control.is_checked()
        # On from last time: the app may only go on once it's asked again.
        page = fresh("/src/devices.js", {"by_heat: true": "on: true, by_heat: true"})
        go(page, "Fans")
        page.get_by_role("button", name="Continue").click()
        page.get_by_role("button", name="Continue").wait_for(state="detached", timeout=4000)

    def cards_without_fan_control():
        page = fresh("/src/api.js", {"lowest: 30": "lowest: null"})
        go(page, "Fans")
        page.get_by_text("The app can only show these fans.").wait_for(timeout=3000)
        assert page.get_by_role("switch", name="Control the fan speed").count() == 0
        page = fresh("/src/api.js", {"cards: [demoCard()]": "cards: []"})
        page.wait_for_timeout(300)
        assert page.get_by_role("complementary").get_by_role("button", name="Fans").count() == 0

    failed = []
    for check in [
        sent_values_are_remembered,
        damaged_storage_is_ignored,
        a_crashing_page_keeps_the_rest,
        settings_save_themselves,
        one_apply_for_the_mouse,
        quick_changes_all_survive,
        saving_leaves_other_fields_alone,
        double_click_sends_once,
        undo_outlasts_other_messages,
        messages_dont_move_the_page,
        profiles_rename_and_undo,
        activity_shows_alerts_first,
        every_light_has_a_tab,
        missing_hardware_is_hidden,
        unplugged_hardware_stays,
        a_pc_with_nothing_supported,
        a_headset_alone_has_no_lights,
        only_the_zones_the_board_has,
        a_card_that_saves_plays_its_own_effects,
        the_hardware_report_is_copied,
        a_synced_light_shows_what_it_plays,
        a_board_that_has_not_answered_yet,
        a_mouse_with_only_lights_and_battery,
        hardware_remembered_by_an_older_version,
        another_model_of_the_same_kind,
        last_known_battery_is_shown,
        headset_settings_are_those_it_has,
        a_setting_says_what_else_it_does,
        another_mouse_has_its_settings,
        another_keyboard_changes_its_keys,
        a_mouse_that_sleeps_can_be_asked_again,
        a_mouse_that_cant_tell_gets_all_defaults,
        lights_wait_for_apply,
        lights_can_be_discarded_and_reset,
        the_mouse_resets_too,
        headset_settings_go_out_together,
        one_refusal_is_not_hidden_by_the_rest,
        barracuda_settings,
        headset_settings_wait_for_the_makers_app,
        a_refused_headset_setting_goes_back,
        lights_off_everywhere,
        profiles_hold_everything,
        other_devices,
        update_notice,
        updates_can_be_turned_off,
        backup_and_restore,
        shortcuts_are_recorded,
        window_buttons_share_the_header,
        memory_lights_are_an_extra,
        fans_are_shown_and_controlled,
        fan_control_needs_windows_ok,
        cards_without_fan_control,
    ]:
        try:
            check()
            print("ok  ", check.__name__)
        except Exception as e:
            failed.append(check.__name__)
            print("FAIL", check.__name__, "-", (str(e) or "assertion").splitlines()[0])
    browser.close()
    assert not failed, failed
    print("Browser preview smoke checks passed.")
