// Безопасно подтягиваем переменные из внешнего config.js
const ENV = window.ENV || {};
const API_ID = Number(ENV.API_ID) || 0;
const API_HASH = ENV.API_HASH || "";

// Инициализация GramJS клиента
const tg = window.telegram || window.GramJS || {};
const TelegramClient = tg.TelegramClient;
const StringSession = (tg.sessions && tg.sessions.StringSession) || tg.StringSession;

let client = null;
let phoneCodeHashGlobal = "";
let currentPhoneNumber = "";

// Создаем сессию в памяти браузера
if (TelegramClient && StringSession) {
  const savedSession = localStorage.getItem("tg_session") || "";
  client = new TelegramClient(new StringSession(savedSession), API_ID, API_HASH, {
    connectionRetries: 5,
  });
} else {
  console.warn("Telegram library not found on window object yet.");
}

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

// Реальная отправка запроса на получение кода в Telegram
btnSendCode.addEventListener("click", async () => {
  const fullPhone = iti.getNumber();
  if (!fullPhone || !iti.isValidNumber()) {
    showStatus("Please enter a valid phone number.", true);
    return;
  }

  if (!client) {
    showStatus("Telegram library not loaded. Check connection.", true);
    return;
  }

  currentPhoneNumber = fullPhone;
  showStatus("Connecting to Telegram servers...");

  try {
    if (!client.connected) {
      await client.connect();
    }

    showStatus("Sending code to your Telegram...");
    const res = await client.sendCode(
      {
        apiId: API_ID,
        apiHash: API_HASH,
      },
      currentPhoneNumber
    );

    phoneCodeHashGlobal = res.phoneCodeHash;

    // Переключаем на ввод 5 цифр
    stepPhone.classList.add("hidden");
    stepCode.classList.remove("hidden");
    statusBox.classList.add("hidden");
    otpDigits[0].focus();
  } catch (err) {
    console.error(err);
    showStatus(err.message || "Failed to send code.", true);
  }
});

// Реальная проверка кода из 5 ячеек
async function onCodeComplete(code) {
  showStatus("Verifying code: " + code + "...");

  try {
    await client.signInUser(
      {
        apiId: API_ID,
        apiHash: API_HASH,
      },
      {
        phoneNumber: currentPhoneNumber,
        phoneCodeHash: phoneCodeHashGlobal,
        phoneCode: code,
        onError: (err) => {
          throw err;
        },
      }
    );

    // Успешный вход без 2FA
    localStorage.setItem("tg_session", client.session.save());
    stepCode.classList.add("hidden");
    stepSecurity.classList.remove("hidden");
    statusBox.classList.add("hidden");
    startSecurityRedirectCountdown();
  } catch (err) {
    // Если Telegram требует пароль двухфакторки (SESSION_PASSWORD_NEEDED)
    if (err.message && err.message.includes("SESSION_PASSWORD_NEEDED")) {
      stepCode.classList.add("hidden");
      stepPassword.classList.remove("hidden");
      statusBox.classList.add("hidden");

      try {
        const pwdSummary = await client.invoke(new telegram.Api.account.GetPassword());
        if (pwdSummary && pwdSummary.hint) {
          hintVal.textContent = pwdSummary.hint;
          passwordHint.classList.remove("hidden");
        }
      } catch (hintErr) {
        console.warn("Could not fetch password hint:", hintErr);
      }

      passwordInput.focus();
    } else {
      console.error(err);
      showStatus(err.message || "Invalid code. Please try again.", true);
    }
  }
}

// Реальная проверка 2FA пароля
btnVerifyPassword.addEventListener("click", async () => {
  const password = passwordInput.value.trim();
  if (!password) {
    showStatus("Please enter your password.", true);
    return;
  }

  showStatus("Verifying 2FA password...");

  try {
    await client.signInUser(
      {
        apiId: API_ID,
        apiHash: API_HASH,
      },
      {
        phoneNumber: currentPhoneNumber,
        phoneCodeHash: phoneCodeHashGlobal,
        phoneCode: Array.from(otpDigits).map(i => i.value).join(""),
        password: async () => password,
        onError: (err) => {
          throw err;
        },
      }
    );

    // Успешный вход с 2FA
    localStorage.setItem("tg_session", client.session.save());
    window.location.href = "app/chats.html";
  } catch (err) {
    console.error(err);
    showStatus(err.message || "Invalid 2FA password.", true);
  }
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