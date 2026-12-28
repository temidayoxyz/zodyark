"""Run against pnpm dev with the optional Playwright Python package installed."""
from shutil import which

from playwright.sync_api import sync_playwright


VIEWS = [
    "Internet Weather", "Data usage", "Diagnosis", "Router", "Reports",
    "Assistant", "Settings", "Timeline", "Overview",
]


def main():
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(executable_path=which("chromium"))
        page = browser.new_page(viewport={"width": 1180, "height": 760})
        errors = []
        page.on("pageerror", lambda error: errors.append(error))
        page.goto("http://127.0.0.1:1420/")
        for _ in range(4):
            page.get_by_text("Continue", exact=True).click()
        page.get_by_text("Start monitoring", exact=True).click()
        page.locator(".overview-page").wait_for()
        nav = page.get_by_role("navigation", name="Main navigation")
        page.get_by_role("button", name="Collapse sidebar").click()
        nav.get_by_role("button", name="Settings", exact=True).click()
        page.get_by_role("heading", name="Settings", exact=True).first.wait_for()
        page.keyboard.press("Control+Backslash")
        page.get_by_role("button", name="Collapse sidebar").wait_for()
        nav.get_by_role("button", name="Overview", exact=True).click()
        page.get_by_role("button", name="Jitter").click()
        assert page.get_by_label("Chart metric", exact=True).input_value() == "1"
        page.locator(".bars").press("ArrowLeft")
        page.locator(".bars output").wait_for()
        for theme in ["light", "dark"]:
            page.emulate_media(color_scheme=theme, reduced_motion="reduce")
            for width, height in [(920, 640), (1180, 760)]:
                page.set_viewport_size({"width": width, "height": height})
                for name in VIEWS:
                    nav.get_by_role("button", name=name, exact=True).click()
                    if name == "Overview":
                        page.locator(".overview-page h1").wait_for()
                    else:
                        page.get_by_role("heading", name=name, exact=True).first.wait_for()
                    overflow = page.locator(".main-region").evaluate(
                        "element => element.scrollWidth - element.clientWidth"
                    )
                    assert overflow == 0, (theme, name, width, overflow)
        page.keyboard.press("Control+k")
        page.get_by_role("textbox", name="Find a view").fill("Assistant")
        page.keyboard.press("Enter")
        page.get_by_text("Configure a provider").click()
        page.get_by_text("List local models").wait_for()
        assert not errors, errors
        browser.close()
        print("Verified onboarding, 36 route/theme/size combinations and provider navigation")


if __name__ == "__main__":
    main()
