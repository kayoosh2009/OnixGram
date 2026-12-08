// Безопасно подтягиваем переменные из внешнего config.js
const ENV = window.ENV || {};
const API_ID = Number(ENV.API_ID) || 0;
const API_HASH = ENV.API_HASH || "";

// Инициализация GramJS клиента
const tg = window.telegram || {};
const TelegramClient = tg.TelegramClient;
const StringSession = (tg.sessions && tg.sessions.StringSession) || tg.StringSession;

let client = null;
let phoneCodeHashGlobal = "";
let currentPhoneNumber = "";

if (TelegramClient && StringSession && API_ID && API_HASH) {
  try {
    const savedSession = localStorage.getItem("tg_session") || "";
    client = new TelegramClient(new StringSession(savedSession), API_ID, API_HASH, {
      connectionRetries: 5,
      useWSS: true,
    });
    console.log("Telegram Client ready! (•̀ᴗ•́)و");
  } catch (e) {
    console.error("Client init error:", e);
  }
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

// Инициализируем модуль 5 ячеек
setupOtpInputs(otpDigits, onCodeComplete);

// Отправка запроса на получение кода
btnSendCode.addEventListener("click", async () => {
  const fullPhone = iti.getNumber();
  if (!fullPhone || !iti.isValidNumber()) {
    showStatus("Please enter a valid phone number.", true);
    return;
  }

  if (!client) {
    showStatus("Telegram client not initialized. Check config.js.", true);
    return;
  }

  currentPhoneNumber = fullPhone;
  showStatus("Connecting to Telegram WebSocket...");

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

    // Переключаем на 5 ячеек ввода
    stepPhone.classList.add("hidden");
    stepCode.classList.remove("hidden");
    statusBox.classList.add("hidden");
    otpDigits[0].focus();
  } catch (err) {
    console.error(err);
    showStatus(err.message || "Failed to send code.", true);
  }
});

// Прямой вызов авторизации в Telegram API
async function onCodeComplete(code) {
  showStatus("Verifying code: " + code + "...");

  try {
    const userAuth = await client.invoke(
      new tg.Api.auth.SignIn({
        phoneNumber: currentPhoneNumber,
        phoneCodeHash: phoneCodeHashGlobal,
        phoneCode: code,
      })
    );

    // Успешный вход без 2FA
    localStorage.setItem("tg_session", client.session.save());
    stepCode.classList.add("hidden");
    stepSecurity.classList.remove("hidden");
    statusBox.classList.add("hidden");
    startSecurityRedirectCountdown();
  } catch (err) {
    const errMsg = err.message || err.errorMessage || "";

    // Telegram просит пароль двухфакторной аутентификации (2FA)
    if (errMsg.includes("SESSION_PASSWORD_NEEDED")) {
      stepCode.classList.add("hidden");
      stepPassword.classList.remove("hidden");
      statusBox.classList.add("hidden");

      try {
        const pwdSummary = await client.invoke(new tg.Api.account.GetPassword());
        if (pwdSummary && pwdSummary.hint) {
          hintVal.textContent = pwdSummary.hint;
          passwordHint.classList.remove("hidden");
        }
      } catch (hintErr) {
        console.warn("Could not fetch password hint:", hintErr);
      }

      passwordInput.focus();
    } else {
      console.error("Auth error:", err);
      showStatus(errMsg || "Invalid code. Please try again.", true);
    }
  }
}

// Прямая проверка 2FA облачного пароля через SRP
btnVerifyPassword.addEventListener("click", async () => {
  const password = passwordInput.value.trim();
  if (!password) {
    showStatus("Please enter your password.", true);
    return;
  }

  showStatus("Verifying 2FA password...");

  try {
    // Получаем функцию расчета SRP-хэша из GramJS
    const computeSRP =
      tg.computeCheckPassword ||
      (tg.Password && tg.Password.computeCheckPassword) ||
      (tg.helpers && tg.helpers.computeCheckPassword);

    if (!computeSRP) {
      throw new Error("SRP password algorithm not found in GramJS bundle.");
    }

    // Запрашиваем параметры соли и алгоритма у Telegram
    const pwdSummary = await client.invoke(new tg.Api.account.GetPassword());

    // Вычисляем SRP хэш
    let passwordSrp;
    try {
      passwordSrp = await computeSRP(pwdSummary, password);
    } catch {
      passwordSrp = await computeSRP(password, pwdSummary);
    }

    // Отправляем вычисленный хэш в Telegram
    await client.invoke(
      new tg.Api.auth.CheckPassword({
        password: passwordSrp,
      })
    );

    // Сохраняем готовую авторизованную сессию
    localStorage.setItem("tg_session", client.session.save());
    window.location.href = "app/chats.html";
  } catch (err) {
    console.error("2FA error:", err);
    showStatus(err.errorMessage || err.message || "Invalid 2FA password.", true);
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