// Модуль переключения темной и светлой темы
const themeLink = document.getElementById("theme-link");
const themeBtn = document.getElementById("theme-toggle");
const themeIcon = document.getElementById("theme-icon");

let currentTheme = localStorage.getItem("app_theme") || "dark";
applyTheme(currentTheme);

if (themeBtn) {
  themeBtn.addEventListener("click", () => {
    currentTheme = currentTheme === "dark" ? "light" : "dark";
    applyTheme(currentTheme);
  });
}

function applyTheme(theme) {
  const prefix = window.location.pathname.includes("/app/") ? "../" : "";
  document.documentElement.setAttribute("data-theme", theme);

  if (theme === "light") {
    if (themeLink) themeLink.setAttribute("href", prefix + "style/light.css");
    if (themeIcon) themeIcon.src = prefix + "assets/icons/dark.png";
  } else {
    if (themeLink) themeLink.setAttribute("href", prefix + "style/dark.css");
    if (themeIcon) themeIcon.src = prefix + "assets/icons/light.png";
  }
  localStorage.setItem("app_theme", theme);
}