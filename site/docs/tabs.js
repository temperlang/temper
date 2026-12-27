// Tabs, from build.py's tabbed divs: each pair's label becomes a tab, and
// only the chosen tab's panel shows. Without this script, each panel
// shows under its label. Choosing a tab chooses it, by its label's text,
// in every group on the page that has it, and is remembered, so a reader
// who picks Python keeps seeing Python.
(() => {
  const KEY = "temper-tab";
  const groups = [];
  let serial = 0;

  function remembered() {
    try {
      return localStorage.getItem(KEY);
    } catch {
      return null; // Storage may be refused, as in some private windows.
    }
  }

  function remember(name) {
    try {
      localStorage.setItem(KEY, name);
    } catch {
      // Not remembered, then.
    }
  }

  function choose(group, index) {
    group.tabs.forEach((tab, i) => {
      const chosen = i === index;
      tab.setAttribute("aria-selected", String(chosen));
      tab.tabIndex = chosen ? 0 : -1;
      group.panels[i].hidden = !chosen;
    });
  }

  function chooseEverywhere(name) {
    for (const group of groups) {
      const i = group.names.indexOf(name);
      if (i >= 0) choose(group, i);
    }
  }

  function setUp(root) {
    const pairs = [...root.children].filter((e) => e.classList.contains("tab-pair"));
    if (!pairs.length) return;
    const list = document.createElement("div");
    list.className = "tab-list";
    list.setAttribute("role", "tablist");
    const group = { tabs: [], panels: [], names: [] };
    pairs.forEach((pair, i) => {
      const label = pair.querySelector(":scope > .tab-label");
      const panel = pair.querySelector(":scope > .tab-panel");
      const id = `tab-${++serial}`;
      const tab = document.createElement("button");
      tab.type = "button";
      tab.className = "tab";
      tab.id = id;
      tab.setAttribute("role", "tab");
      tab.setAttribute("aria-controls", `${id}-panel`);
      // A label's links can't be in a button; its other markup, such as
      // code, can.
      if (label.querySelector("a")) tab.textContent = label.textContent.trim();
      else tab.append(...[...label.childNodes].map((n) => n.cloneNode(true)));
      panel.id = `${id}-panel`;
      panel.setAttribute("role", "tabpanel");
      panel.setAttribute("aria-labelledby", id);
      const name = label.textContent.trim();
      tab.addEventListener("click", () => {
        remember(name);
        chooseEverywhere(name);
      });
      list.append(tab);
      group.tabs.push(tab);
      group.panels.push(panel);
      group.names.push(name);
    });
    list.addEventListener("keydown", (event) => {
      const at = group.tabs.indexOf(document.activeElement);
      if (at < 0) return;
      const n = group.tabs.length;
      const to = { ArrowLeft: at - 1 + n, ArrowRight: at + 1, Home: 0, End: n - 1 }[event.key];
      if (to === undefined) return;
      event.preventDefault();
      remember(group.names[to % n]);
      chooseEverywhere(group.names[to % n]);
      group.tabs[to % n].focus();
    });
    root.prepend(list);
    root.classList.add("tabs-on");
    const wanted = group.names.indexOf(remembered());
    choose(group, wanted >= 0 ? wanted : 0);
    groups.push(group);
  }

  document.querySelectorAll(".tabbed").forEach(setUp);
})();
