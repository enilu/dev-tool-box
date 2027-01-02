import { t } from "./i18n.js";

export function setupColorPicker({ toolbar, input, onColor, status }) {
  const screen = document.createElement("button");
  screen.id = "pick-screen-color";
  screen.type = "button";
  screen.className = "panel-action";
  screen.textContent = t("Pick screen color", "屏幕取色");
  screen.title = t("Choose a color anywhere on screen; Esc to cancel", "从屏幕任意位置选择颜色，按 Esc 取消");

  const label = document.createElement("label");
  label.className = "color-palette-field";
  const name = document.createElement("span");
  name.textContent = t("Palette", "调色板");
  const palette = document.createElement("input");
  palette.id = "color-palette";
  palette.type = "color";
  palette.value = "#28745a";
  palette.setAttribute("aria-label", t("Choose a color", "选择颜色"));
  label.append(name, palette);
  toolbar.append(screen, label);

  const supported = globalThis.isSecureContext && typeof globalThis.EyeDropper === "function";
  if (!supported) {
    screen.disabled = true;
    const hint = document.createElement("span");
    hint.id = "screen-color-hint";
    hint.className = "color-picker-hint";
    hint.textContent = t("Screen picking is unavailable in this browser. Use the palette.", "当前浏览器不支持屏幕取色，可使用调色板。");
    screen.title = hint.textContent;
    screen.setAttribute("aria-describedby", hint.id);
    toolbar.append(hint);
  }

  let generation = 0, controller;
  const resetButton = () => {
    screen.disabled = !supported;
    screen.removeAttribute("aria-busy");
    screen.textContent = t("Pick screen color", "屏幕取色");
  };
  const cancel = () => {
    generation++;
    controller?.abort();
    controller = undefined;
    resetButton();
  };
  palette.addEventListener("input", () => {
    cancel();
    onColor(palette.value);
  });
  screen.addEventListener("click", async () => {
    if (!supported || controller) return;
    const job = ++generation;
    controller = new AbortController();
    screen.disabled = true;
    screen.setAttribute("aria-busy", "true");
    screen.textContent = t("Picking…", "取色中…");
    status(t("Click anywhere on screen to pick a color; Esc to cancel.", "点击屏幕任意位置取色，按 Esc 取消。"));
    try {
      // Call directly from the click handler to retain browser user activation.
      const result = await new EyeDropper().open({ signal: controller.signal });
      if (job !== generation) return;
      if (!/^#[0-9a-f]{6}$/i.test(result.sRGBHex)) throw new Error("Invalid color");
      palette.value = result.sRGBHex;
      onColor(result.sRGBHex);
    } catch (error) {
      if (job !== generation) return;
      status(error.name === "AbortError"
        ? t("Color picking cancelled.", "已取消取色。")
        : t("Color picking failed. Try again or use the palette.", "取色失败，请重试或使用调色板。"), error.name !== "AbortError");
    } finally {
      if (job === generation) {
        controller = undefined;
        resetButton();
      }
    }
  });
  for (const id of ["clear", "sample"]) document.getElementById(id)?.addEventListener("click", cancel);
  document.getElementById("action")?.addEventListener("change", cancel);
  input.addEventListener("input", cancel);
  window.addEventListener("pagehide", cancel);
  return {
    sync(hex) {
      if (/^#[0-9a-f]{6}$/i.test(hex)) palette.value = hex;
    },
  };
}
