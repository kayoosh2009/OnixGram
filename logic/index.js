// Безопасно подтягиваем переменные из внешнего config.js
const ENV = window.ENV || {};
const API_ID = Number(ENV.API_ID) || 0;
const API_HASH = ENV.API_HASH || "";

// Переключение темы (Dark / Light)
const themeLink = document.getElementById("theme-link");
const themeBtn = document.getElementById("theme-toggle");
const themeIcon = document.getElementById("theme-icon");

// Проверяем сохраненную тему или системные настройки
let currentTheme = localStorage.getItem("app_theme") || "dark";
applyTheme(currentTheme);

themeBtn.addEventListener("click", () => {
  currentTheme = currentTheme === "dark" ? "light" : "dark";
  applyTheme(currentTheme);
});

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

// UI элементы формы авторизации
const stepPhone = document.getElementById("step-phone");
const stepCode = document.getElementById("step-code");
const stepPassword = document.getElementById("step-password");

const phoneInput = document.getElementById("phone-input");
const codeInput = document.getElementById("code-input");

// Инициализация библиотеки стран и масок номеров
const iti = window.intlTelInput(phoneInput, {
  initialCountry: "auto",
  separateDialCode: true,
  geoIpLookup: callback => {
    fetch("https://ipapi.co/json")
      .then(res => res.json())
      .then(data => callback(data.country_code))
      .catch(() => callback("us"));
  },
  utilsScript: "https://cdn.jsdelivr.net/npm/intl-tel-input@19.5.6/build/js/utils.js",
});
const passwordInput = document.getElementById("password-input");

const btnSendCode = document.getElementById("btn-send-code");
const btnVerifyCode = document.getElementById("btn-verify-code");
const btnVerifyPassword = document.getElementById("btn-verify-password");
const btnBackToPhone = document.getElementById("btn-back-to-phone");
const statusBox = document.getElementById("status-message");

// Вспомогательная функция вывода статуса
function showStatus(text, isError = false) {
  statusBox.textContent = text;
  statusBox.classList.remove("hidden");
  if (isError) {
    statusBox.classList.add("error");
  } else {
    statusBox.classList.remove("error");
  }
}

// Переключение между шагами формы
btnBackToPhone.addEventListener("click", () => {
  stepCode.classList.add("hidden");
  stepPassword.classList.add("hidden");
  stepPhone.classList.remove("hidden");
  statusBox.classList.add("hidden");
});

// Заглушки событий авторизации (готовы к интеграции с GramJS)
btnSendCode.addEventListener("click", () => {
  // Получаем стандартизированный номер в формате E.164 (+1234567890)
  const fullPhone = iti.getNumber();
  if (!fullPhone || !iti.isValidNumber()) {
    showStatus("Please enter a valid phone number.", true);
    return;
  }
  
  showStatus("Sending code to Telegram...");
  
  // Имитация перехода к шагу 2 (для проверки верстки)
  setTimeout(() => {
    stepPhone.classList.add("hidden");
    stepCode.classList.remove("hidden");
    showStatus("Code sent! Check your Telegram app.");
  }, 600);
});

btnVerifyCode.addEventListener("click", () => {
  const code = codeInput.value.trim();
  if (!code) {
    showStatus("Please enter the code.", true);
    return;
  }
  
  showStatus("Verifying code...");
});

btnVerifyPassword.addEventListener("click", () => {
  const password = passwordInput.value.trim();
  if (!password) {
    showStatus("Please enter your password.", true);
    return;
  }

  showStatus("Verifying 2FA password...");
});

// Проверка наличия ключей при старте
if (!API_ID || !API_HASH) {
  showStatus("Warning: API_ID or API_HASH missing in config.js!", true);
}