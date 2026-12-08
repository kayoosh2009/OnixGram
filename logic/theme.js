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
  if (theme === "light") {
    themeLink.setAttribute("href", "style/light.css");
    themeIcon.src = "assets/icons/dark.png";
  } else {
    themeLink.setAttribute("href", "style/dark.css");
    themeIcon.src = "assets/icons/light.png";
  }
  localStorage.setItem("app_theme", theme);
}