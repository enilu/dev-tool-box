function localDraft({ key, validate, getValue, applyValue, initialValue, host, status }) {
  const zh = document.documentElement.lang === "zh-CN", t = (en, cn) => zh ? cn : en;
  let lastRaw = null, dirty = false, paused = false, applying = false, timer;
  const conflict = document.createElement("div");
  conflict.className = "local-draft-conflict";
  conflict.hidden = true;
  const label = document.createElement("span");
  label.textContent = t("Local data changed in another tab. Choose which version to keep.", "本地数据已变化，请选择保留哪个版本，避免覆盖其他标签页的内容。");
  conflict.append(label);
  host.prepend(conflict);
  function decode(raw) {
    const value = raw === null ? structuredClone(initialValue) : JSON.parse(raw);
    validate(value);
    return value;
  }
  function apply(raw) {
    const value = decode(raw);
    applying = true;
    try {
      applyValue(value);
    } finally {
      applying = false;
    }
    lastRaw = raw;
    dirty = false;
    paused = false;
    conflict.hidden = true;
    clearTimeout(timer);
  }
  function save() {
    clearTimeout(timer);
    if (!dirty || paused) return;
    try {
      const value = getValue();
      validate(value);
      const raw = JSON.stringify(value);
      if (new TextEncoder().encode(raw).length > 1024 * 1024) throw Error(t("Local data exceeds 1 MiB. Export a backup.", "本地数据超过 1 MiB，请导出备份。"));
      if (localStorage.getItem(key) !== lastRaw) {
        paused = true;
        conflict.hidden = false;
        status(t("Auto-save paused: local data changed. Choose a version above.", "本地数据有变化，自动保存已暂停，请在上方选择保留的版本。"), true);
        return;
      }
      localStorage.setItem(key, raw);
      lastRaw = raw;
      dirty = false;
      status(t("Saved locally", "已本地保存"));
    } catch (error) {
      status(t("Local save failed. Export or download a backup.", "本地保存失败，请导出或下载备份。") + (error instanceof RangeError ? " " + error.message : ""), true);
    }
  }
  function changed() {
    if (applying) return;
    dirty = true;
    clearTimeout(timer);
    if (paused) {
      status(t("Auto-save paused; choose a version above.", "自动保存已暂停，请在上方选择保留的版本。"), true);
      return;
    }
    status(t("Saving locally…", "正在本地保存…"));
    timer = setTimeout(save, 300);
  }
  for (const [name, handler] of [
    [t("Use saved version", "使用已保存版本"), () => {
      try {
        apply(localStorage.getItem(key));
        status(t("Local data restored", "已恢复本地数据"));
      } catch {
        status(t("Saved data cannot be read; export the current version before replacing it.", "无法读取已保存数据，请先导出当前内容，再选择覆盖保存。"), true);
      }
    }],
    [t("Save this version", "覆盖保存此页内容"), () => {
      try {
        lastRaw = localStorage.getItem(key);
        paused = false;
        dirty = true;
        conflict.hidden = true;
        save();
      } catch {
        status(t("Local storage unavailable; export a backup.", "本地存储不可用，请导出备份。"), true);
      }
    }]
  ]) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "panel-action";
    button.textContent = name;
    button.addEventListener("click", handler);
    conflict.append(button);
  }
  try {
    lastRaw = localStorage.getItem(key);
    apply(lastRaw);
    status(lastRaw === null ? t("Auto-save on this browser", "自动保存在当前浏览器") : t("Local data restored", "已恢复本地数据"));
  } catch {
    applying = true;
    try {
      applyValue(structuredClone(initialValue));
    } finally {
      applying = false;
    }
    if (lastRaw !== null) {
      paused = true;
      conflict.hidden = false;
    }
    status(t("Local data unavailable. Export important content as a backup.", "无法读取本地数据，重要内容请导出备份。"), true);
  }
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) save();
  });
  host.addEventListener("focusout", save);
  window.addEventListener("pagehide", save);
  window.addEventListener("beforeunload", (event) => {
    save();
    if (dirty) {
      event.preventDefault();
      event.returnValue = "";
    }
  });
  window.addEventListener("storage", (event) => {
    if (event.storageArea !== localStorage) return;
    if (event.key !== key && event.key !== null) return;
    const raw = event.key === null ? null : event.newValue;
    if (raw === lastRaw) return;
    if (dirty) {
      paused = true;
      clearTimeout(timer);
      conflict.hidden = false;
      status(t("Another tab changed local data; auto-save paused.", "其他标签页修改了本地数据，自动保存已暂停。"), true);
    } else {
      try {
        apply(raw);
        status(t("Updated from another tab", "已同步其他标签页的本地数据"));
      } catch {
        paused = true;
        conflict.hidden = false;
        status(t("Could not read the updated local data.", "无法读取更新后的本地数据。"), true);
      }
    }
  });
  return { changed, save };
}
export {
  localDraft
};
