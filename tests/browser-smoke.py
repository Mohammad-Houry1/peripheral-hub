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
    assert page.locator("img").count() == 3
    page.get_by_role("button", name="Device settings").first.click()
    page.get_by_label("Stage 1", exact=True).fill("450")
    page.get_by_role("button", name="Apply changes").click()
    page.get_by_role("button", name="Confirm", exact=True).click()
    page.get_by_text("Mouse settings: Preview only", exact=False).wait_for()
    page.get_by_role("button", name="Lighting", exact=True).click()
    page.get_by_role("complementary").get_by_role("button", name="Activity", exact=True).click()
    page.get_by_text("Battery history", exact=True).wait_for()
    page.get_by_role("button", name="Settings", exact=True).click()
    page.get_by_text("Hardware diagnostics", exact=True).wait_for()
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

    def failed_values_are_forgotten():
        assert send_dpi(fresh("/src/api.js", {"error: false": "error: true"})) == "400"

    def closing_early_keeps_the_value():
        # The result never arrives, as when the window closes first.
        page = fresh("/src/api.js", {"new CustomEvent(\"hub-preview-result\"": "new CustomEvent(\"lost\""})
        go(page, "Glorious")
        page.get_by_label("Stage 1", exact=True).fill("550")
        page.get_by_role("button", name="Apply changes").click()
        page.get_by_role("button", name="Confirm", exact=True).click()
        page.get_by_role("dialog").wait_for(state="hidden")
        page.reload(wait_until="networkidle")
        go(page, "Glorious")
        assert page.get_by_label("Stage 1", exact=True).input_value() == "550"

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
        page.get_by_text("Mouse settings: Preview only", exact=False).wait_for()
        # Only what changed was sent, and the confirmation doesn't come back.
        sent = lambda: json.loads(page.evaluate("localStorage.getItem('sent')"))
        assert sent() == {"Debounce": 8}, sent()
        page.get_by_label("Debounce (ms)").fill("9")
        page.get_by_role("button", name="Apply changes").click()
        page.wait_for_function("localStorage.getItem('sent') === '{\"Debounce\":9}'", timeout=3000)
        assert page.get_by_role("dialog").count() == 0
        page.get_by_role("button", name="Send all again").wait_for(timeout=3000)

    # Saving takes a moment in the real app: disk, tray menu, then a fresh read.
    slow_save = {"demo.config = copy(config);": "await new Promise((r) => setTimeout(r, 500)); demo.config = copy(config);"}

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
        assert json.loads(page.evaluate("localStorage.getItem('sent')")) == {"Debounce": 8}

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
        assert tabs.all_inner_texts() == ["Sync", "Keyboard", "Mouse", "Motherboard", "Graphics card"], tabs.all_inner_texts()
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
        f'present: true,\n      status: "{status}",\n      model: hardware.{part}[0].name': f'present: false, status: "{status}"'
        for part, status in [("keyboard", "Wired USB • no battery"), ("board", "On"), ("gpu", "On")]
    }

    def missing_hardware_is_hidden():
        page = fresh("/src/api.js", others)
        page.get_by_role("heading", name="Barracuda X").wait_for(timeout=3000)
        assert page.get_by_text("Alloy Origins").count() == 0
        assert page.get_by_text("Lights inside your PC").count() == 0
        go(page, "Lighting")
        assert page.get_by_role("tab").all_inner_texts() == ["Sync", "Mouse"]
        assert page.get_by_role("switch").count() == 1
        page.get_by_role("button", name="Sync all", exact=True).click()
        page.get_by_role("button", name="Confirm", exact=True).click()
        page.get_by_text("Everything synced").wait_for(timeout=3000)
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
        page.get_by_text("Gigabyte Z890 EAGLE WIFI7 PLUS").wait_for(timeout=3000)
        go(page, "Lighting")
        page.get_by_text("No supported devices found").wait_for(timeout=3000)
        assert page.get_by_role("tab").count() == 0

    def a_headset_alone_has_no_lights():
        page = fresh("/src/api.js", {**others, "model: hardware.mouse[0].name,\n      present: true": "present: false"})
        page.get_by_role("heading", name="Barracuda X").wait_for(timeout=3000)
        go(page, "Lighting")
        page.get_by_text("None of your devices have lights").wait_for(timeout=3000)

    def fewer_zones_than_the_board_lists():
        page = fresh("/src/api.js", {"config: { ...defaultConfig }": "config: { ...defaultConfig, board_rgb: true, zones: defaultConfig.zones.slice(0, 4) }"})
        go(page, "Lighting")
        page.get_by_role("switch", name="Sync RGB strip header").wait_for(state="attached", timeout=3000)
        page.get_by_role("tab", name="Motherboard").click()
        page.get_by_role("button", name="RGB strip header").wait_for(timeout=3000)

    def a_new_model_needs_only_an_entry():
        page = fresh("/src/hardware.json", {"Model D Wireless": "Model Z Test", "mouse.png": "none.png", "Header 1": "Fan header", "RTX 3070 Eagle OC": "Card Z Test"})
        page.get_by_role("heading", name="Model Z Test").wait_for(timeout=3000)
        go(page, "Glorious Model Z Test")
        page.get_by_role("button", name="Send all again").wait_for(timeout=3000)
        go(page, "Lighting")
        page.get_by_role("switch", name="Sync Fan header").wait_for(state="attached", timeout=3000)
        page.get_by_role("tab", name="Graphics card").click()
        page.get_by_text("Card Z Test").first.wait_for(timeout=3000)

    def last_known_battery_is_shown():
        last = "headset_last: { time: now() - 7300, device: 'headset', percent: 49, cable: false }, mouse_est: 14.5"
        page = fresh("/src/api.js", {"percent: 38": "percent: null", "mouse_est: 14.5": last})
        page.get_by_text("Last known, 2 h ago").wait_for(timeout=3000)
        page.get_by_text("49%").wait_for(timeout=3000)
        go(page, "Razer")
        page.get_by_text("Last known, 2 h ago").wait_for(timeout=3000)

    failed = []
    for check in [
        sent_values_are_remembered,
        failed_values_are_forgotten,
        closing_early_keeps_the_value,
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
        fewer_zones_than_the_board_lists,
        a_new_model_needs_only_an_entry,
        last_known_battery_is_shown,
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
