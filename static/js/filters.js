const all = document.getElementById("toggle-all");
const filters = [...document.querySelectorAll(".filters input")];
const allOn = () => filters.every((f) => f.checked);
const sync = () => all.setAttribute("aria-pressed", allOn());
all.addEventListener("click", () => {
  const on = !allOn();
  for (const f of filters) f.checked = on;
  sync();
});
for (const f of filters) f.addEventListener("change", sync);
// Browsers may restore earlier selections when the page is reopened.
addEventListener("pageshow", sync);
all.hidden = false;
