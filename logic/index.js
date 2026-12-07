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
const stepSecurity = document.getElementById("step-security-warning");

const phoneInput = document.getElementById("phone-input");
const otpDigits = document.querySelectorAll(".otp-digit");
const passwordInput = document.getElementById("password-input");
const passwordHint = document.getElementById("password-hint");
const hintVal = document.getElementById("hint-val");
const countdownEl = document.getElementById("countdown");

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

const btnSendCode = document.getElementById("btn-send-code");
const btnVerifyPassword = document.getElementById("btn-verify-password");
const btnProceedApp = document.getElementById("btn-proceed-app");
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

// Логика перехода назад к телефону
btnBackToPhone.addEventListener("click", () => {
  stepCode.classList.add("hidden");
  stepPassword.classList.add("hidden");
  stepSecurity.classList.add("hidden");
  stepPhone.classList.remove("hidden");
  statusBox.classList.add("hidden");
  otpDigits.forEach(input => (input.value = ""));
});

// Автопереключение и логика 5 ячеек кода
otpDigits.forEach((input, index) => {
  // Ввод цифры
  input.addEventListener("input", (e) => {
    const val = e.target.value.replace(/\D/g, "");
    e.target.value = val ? val[0] : "";

    if (val && index < otpDigits.length - 1) {
      otpDigits[index + 1].focus();
    }

    // Проверяем, заполнились ли все 5 ячеек
    const fullCode = Array.from(otpDigits).map(i => i.value).join("");
    if (fullCode.length === 5) {
      onCodeComplete(fullCode);
    }
  });

  // Удаление назад
  input.addEventListener("keydown", (e) => {
    if (e.key === "Backspace" && !input.value && index > 0) {
      otpDigits[index - 1].focus();
    }
  });

  // Вставка целого кода (Ctrl+V / Cmd+V)
  input.addEventListener("paste", (e) => {
    e.preventDefault();
    const pasteData = (e.clipboardData || window.clipboardData).getData("text").replace(/\D/g, "");
    if (!pasteData) return;

    pasteData.slice(0, 5).split("").forEach((char, i) => {
      if (otpDigits[i]) otpDigits[i].value = char;
    });

    const nextIndex = Math.min(pasteData.length, 4);
    otpDigits[nextIndex].focus();

    const fullCode = Array.from(otpDigits).map(i => i.value).join("");
    if (fullCode.length === 5) {
      onCodeComplete(fullCode);
    }
  });
});

// Отправка запроса на получение кода
btnSendCode.addEventListener("click", () => {
  const fullPhone = iti.getNumber();
  if (!fullPhone || !iti.isValidNumber()) {
    showStatus("Please enter a valid phone number.", true);
    return;
  }
  
  showStatus("Connecting and sending code...");

  // Имитируем успешную отправку
  setTimeout(() => {
    stepPhone.classList.add("hidden");
    stepCode.classList.remove("hidden");
    statusBox.classList.add("hidden");
    otpDigits[0].focus();
  }, 500);
});

// Когда все 5 цифр введены
function onCodeComplete(code) {
  showStatus("Verifying code: " + code + "...");

  setTimeout(() => {
    // ДЕМО-ПЕРЕКЛЮЧАТЕЛЬ: Поставь true, чтобы протестировать 2FA экран
    const has2FA = false; 

    if (has2FA) {
      stepCode.classList.add("hidden");
      stepPassword.classList.remove("hidden");
      statusBox.classList.add("hidden");

      // Показываем подсказку (если Telegram вернул хинт)
      const hint = "Favorite pet's name";
      if (hint) {
        hintVal.textContent = hint;
        passwordHint.classList.remove("hidden");
      }
      passwordInput.focus();
    } else {
      // Если 2FA не включен — показываем предупреждение безопасности
      stepCode.classList.add("hidden");
      stepSecurity.classList.remove("hidden");
      statusBox.classList.add("hidden");
      startSecurityRedirectCountdown();
    }
  }, 700);
}

// Отправка 2FA пароля
btnVerifyPassword.addEventListener("click", () => {
  const password = passwordInput.value.trim();
  if (!password) {
    showStatus("Please enter your password.", true);
    return;
  }
  showStatus("Authorizing...");
  setTimeout(() => {
    window.location.href = "app/chats.html";
  }, 600);
});

// Таймер редиректа на страницу чатов
let countdownTimer;
function startSecurityRedirectCountdown() {
  let timeLeft = 4;
  countdownEl.textContent = timeLeft;

  countdownTimer = setInterval(() => {
    timeLeft -= 1;
    countdownEl.textContent = timeLeft;
    if (timeLeft <= 0) {
      clearInterval(countdownTimer);
      window.location.href = "app/chats.html";
    }
  }, 1000);
}

btnProceedApp.addEventListener("click", () => {
  if (countdownTimer) clearInterval(countdownTimer);
  window.location.href = "app/chats.html";
});

// Проверка наличия ключей при старте
if (!API_ID || !API_HASH) {
  showStatus("Warning: API_ID or API_HASH missing in config.js!", true);
}