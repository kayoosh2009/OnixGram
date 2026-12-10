// Основная логика работы с чатами через GramJS
const ENV = window.ENV || {};
const API_ID = Number(ENV.API_ID) || 0;
const API_HASH = ENV.API_HASH || "";

const tg = window.telegram || {};
const TelegramClient = tg.TelegramClient;
const StringSession = (tg.sessions && tg.sessions.StringSession) || tg.StringSession;

const savedSession = localStorage.getItem("tg_session");
if (!savedSession) {
  window.location.href = "../index.html";
}

let client = null;
let allDialogs = [];
let activeDialog = null;

const avatarCache = new Map();
const mediaCache = new Map();

async function loadAvatar(entity, targetEl) {
  if (!entity || !client) return;
  const key = String(entity.id || entity.userId || "");
  if (avatarCache.has(key)) {
    const url = avatarCache.get(key);
    if (url) ChatsUI.setAvatarImage(targetEl, url);
    return;
  }

  try {
    const buffer = await client.downloadProfilePhoto(entity, { isBig: false });
    if (buffer && buffer.length > 0) {
      const blob = new Blob([buffer], { type: "image/jpeg" });
      const url = URL.createObjectURL(blob);
      avatarCache.set(key, url);
      ChatsUI.setAvatarImage(targetEl, url);
    } else {
      avatarCache.set(key, null);
    }
  } catch {
    avatarCache.set(key, null);
  }
}

async function loadMessageMedia(msg, containerEl, onLoaded, onError) {
  if (!msg || !msg.media || !client) {
    if (onError) onError();
    return;
  }
  const key = String(msg.id || "");

  if (mediaCache.has(key)) {
    const url = mediaCache.get(key);
    if (url) {
      const img = document.createElement("img");
      img.className = "msg-media-img";
      img.src = url;
      containerEl.appendChild(img);
      if (onLoaded) onLoaded();
      return;
    }
    if (onError) onError();
    return;
  }

  try {
    const buffer = await client.downloadMedia(msg, {});
    if (buffer && buffer.length > 0) {
      const blob = new Blob([buffer], { type: "image/jpeg" });
      const url = URL.createObjectURL(blob);
      mediaCache.set(key, url);

      const img = document.createElement("img");
      img.className = "msg-media-img";
      img.src = url;
      img.onload = () => { if (onLoaded) onLoaded(); };
      img.onerror = () => { if (onError) onError(); };
      containerEl.appendChild(img);
    } else {
      if (onError) onError();
    }
  } catch {
    if (onError) onError();
  }
}

const searchInput = document.getElementById("chat-search");
const messageForm = document.getElementById("message-form");
const messageInput = document.getElementById("message-input");
const logoutBtn = document.getElementById("btn-logout");
const menuBtn = document.getElementById("btn-menu");
const sideMenu = document.getElementById("side-menu");
const actionBtn = document.getElementById("btn-action");
const actionIcon = document.getElementById("composer-action-icon");

// Открытие и закрытие шторки меню
if (menuBtn && sideMenu) {
  menuBtn.addEventListener("click", (e) => {
    e.stopPropagation();
    sideMenu.classList.toggle("hidden");
  });

  document.addEventListener("click", (e) => {
    if (!sideMenu.contains(e.target) && !menuBtn.contains(e.target)) {
      sideMenu.classList.add("hidden");
    }
  });
}

// Динамическая смена иконки: mic.png если пусто, send.png если есть текст
messageInput.addEventListener("input", () => {
  const hasText = messageInput.value.trim().length > 0;
  if (hasText) {
    actionIcon.src = "../assets/icons/send.png";
    actionIcon.alt = "Send";
    actionBtn.title = "Send message";
  } else {
    actionIcon.src = "../assets/icons/mic.png";
    actionIcon.alt = "Voice message";
    actionBtn.title = "Voice message";
  }
});

async function initTelegramChats() {
  if (!TelegramClient || !API_ID || !API_HASH) {
    alert("Missing GramJS or API credentials.");
    return;
  }

  client = new TelegramClient(new StringSession(savedSession), API_ID, API_HASH, {
    connectionRetries: 5,
    useWSS: true,
  });

  try {
    await client.connect();
    const me = await client.getMe();
    ChatsUI.renderMe(me);
    loadAvatar(me, document.getElementById("me-avatar"));

    allDialogs = await client.getDialogs({ limit: 40 });
    ChatsUI.renderChatList(allDialogs, null, selectDialog, loadAvatar);

    // Подписка на новые сообщения в реальном времени
    if (tg.events && tg.events.NewMessage) {
      client.addEventHandler((event) => {
        const msg = event.message;
        if (!msg) return;

        if (activeDialog && String(msg.chatId) === String(activeDialog.id)) {
          ChatsUI.appendMessage(msg, true, loadMessageMedia);
        }
        refreshDialogsList();
      }, new tg.events.NewMessage({}));
    }
  } catch (err) {
    console.error("Chats init error:", err);
    if (String(err.message || "").includes("AUTH_KEY")) {
      localStorage.removeItem("tg_session");
      window.location.href = "../index.html";
    }
  }
}

async function refreshDialogsList() {
  try {
    allDialogs = await client.getDialogs({ limit: 40 });
    const filter = searchInput.value.trim().toLowerCase();
    const filtered = filter
      ? allDialogs.filter((d) => (d.title || "").toLowerCase().includes(filter))
      : allDialogs;
    ChatsUI.renderChatList(filtered, activeDialog ? activeDialog.id : null, selectDialog, loadAvatar);
  } catch (e) {
    console.warn("Refresh dialogs error:", e);
  }
}

async function selectDialog(dialog) {
  activeDialog = dialog;
  const peerKey = String(dialog.entity ? (dialog.entity.id || dialog.entity.userId || "") : "");
  const cachedPeerAvatar = avatarCache.get(peerKey) || null;
  ChatsUI.openChatHeader(dialog, cachedPeerAvatar);
  if (!cachedPeerAvatar && dialog.entity) {
    loadAvatar(dialog.entity, document.getElementById("peer-avatar"));
  }
  ChatsUI.renderChatList(allDialogs, dialog.id, selectDialog, loadAvatar);

  const container = document.getElementById("messages-container");
  container.innerHTML = '<div class="loading-state">Loading messages...</div>';

  try {
    const messages = await client.getMessages(dialog.entity, { limit: 40 });
    container.innerHTML = "";
    const ordered = [...messages].reverse();
    ordered.forEach((msg) => ChatsUI.appendMessage(msg, false, loadMessageMedia));
    container.scrollTop = container.scrollHeight;
    messageInput.focus();
  } catch (err) {
    console.error("Load messages error:", err);
    container.innerHTML = '<div class="loading-state">Failed to load messages</div>';
  }
}

// Поиск по списку чатов
searchInput.addEventListener("input", () => {
  const query = searchInput.value.trim().toLowerCase();
  const filtered = allDialogs.filter((d) =>
    (d.title || d.name || "").toLowerCase().includes(query)
  );
  ChatsUI.renderChatList(filtered, activeDialog ? activeDialog.id : null, selectDialog, loadAvatar);
});

// Отправка сообщения
messageForm.addEventListener("submit", async (e) => {
  e.preventDefault();
  if (!activeDialog) return;

  const text = messageInput.value.trim();
  if (!text) return;

  messageInput.value = "";
  actionIcon.src = "../assets/icons/mic.png";
  actionIcon.alt = "Voice message";
  actionBtn.title = "Voice message";

  try {
    const sentMsg = await client.sendMessage(activeDialog.entity, { message: text });
    ChatsUI.appendMessage(sentMsg, true, loadMessageMedia);
    refreshDialogsList();
  } catch (err) {
    console.error("Send error:", err);
    messageInput.value = text;
    actionIcon.src = "../assets/icons/send.png";
  }
});

// Выход из аккаунта
logoutBtn.addEventListener("click", async () => {
  try {
    if (client && client.connected) {
      await client.invoke(new tg.Api.auth.LogOut());
    }
  } catch (e) {
    console.warn("LogOut API skipped:", e);
  } finally {
    localStorage.removeItem("tg_session");
    window.location.href = "../index.html";
  }
});

initTelegramChats();