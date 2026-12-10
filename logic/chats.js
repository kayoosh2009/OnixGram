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
let currentLastMsgId = 0;
let liveSyncTimer = null;

const avatarCache = new Map();
const mediaCache = new Map();

// Чистый ID без префиксов -100 и минусов
function normalizeId(id) {
  if (!id) return "";
  return String(id).replace(/^-100/, "").replace(/^-/, "");
}

function matchesPeer(a, b) {
  if (!a || !b) return false;
  const idA = normalizeId(typeof a === "object" ? (a.id || a.chatId || a.userId || a.channelId) : a);
  const idB = normalizeId(typeof b === "object" ? (b.id || b.chatId || b.userId || b.channelId) : b);
  return idA === idB;
}

function saveLocalCache(meData, dialogsData) {
  try {
    if (meData) {
      localStorage.setItem("onix_me", JSON.stringify({
        firstName: meData.firstName,
        lastName: meData.lastName,
        username: meData.username
      }));
    }
    if (dialogsData && dialogsData.length > 0) {
      const serialized = dialogsData.slice(0, 35).map((d) => ({
        id: String(d.id),
        title: d.title || d.name || "",
        name: d.name || "",
        unreadCount: d.unreadCount || 0,
        isChannel: Boolean(d.isChannel),
        isGroup: Boolean(d.isGroup),
        message: d.message ? {
          message: d.message.message || "",
          date: d.message.date,
          media: Boolean(d.message.media)
        } : null
      }));
      localStorage.setItem("onix_dialogs", JSON.stringify(serialized));
    }
  } catch (e) {
    console.warn("Cache write warning:", e);
  }
}

function restoreLocalCache() {
  try {
    const rawMe = localStorage.getItem("onix_me");
    if (rawMe) ChatsUI.renderMe(JSON.parse(rawMe));

    const rawDialogs = localStorage.getItem("onix_dialogs");
    if (rawDialogs) {
      const cached = JSON.parse(rawDialogs);
      allDialogs = cached;
      ChatsUI.renderChatList(cached, null, selectDialog, loadAvatar);
    }
  } catch (e) {
    console.warn("Cache read warning:", e);
  }
}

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

  // Мгновенная отрисовка сохраненных чатов до подключения сети
  restoreLocalCache();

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
    saveLocalCache(me, allDialogs);

    // Подписка на новые сообщения в реальном времени с точным сопоставлением ID
    if (tg.events && tg.events.NewMessage) {
      client.addEventHandler((event) => {
        const msg = event.message;
        if (!msg) return;

        if (activeDialog && matchesPeer(msg.peerId || msg.chatId, activeDialog.id || activeDialog.entity)) {
          const numId = Number(msg.id) || 0;
          if (numId > currentLastMsgId) {
            currentLastMsgId = numId;
            ChatsUI.appendMessage(msg, true, loadMessageMedia);
          }
        }
        refreshDialogsList();
      }, new tg.events.NewMessage({}));
    }

    // Фоновый Live-Sync для мгновенной подгрузки
    if (!liveSyncTimer) {
      liveSyncTimer = setInterval(syncActiveChatMessages, 2200);
    }
  } catch (err) {
    console.error("Chats init error:", err);
    if (String(err.message || "").includes("AUTH_KEY")) {
      localStorage.removeItem("tg_session");
      window.location.href = "../index.html";
    }
  }
}

// Фоновая подгрузка свежих сообщений на лету
async function syncActiveChatMessages() {
  if (!activeDialog || !client || !client.connected || !activeDialog.entity) return;
  try {
    const latest = await client.getMessages(activeDialog.entity, { limit: 6 });
    if (!latest || latest.length === 0) return;

    const newMsgs = latest.filter((m) => (Number(m.id) || 0) > currentLastMsgId);
    if (newMsgs.length > 0) {
      newMsgs.reverse().forEach((msg) => {
        currentLastMsgId = Math.max(currentLastMsgId, Number(msg.id) || 0);
        ChatsUI.appendMessage(msg, true, loadMessageMedia);
      });
    }
  } catch {}
}

async function refreshDialogsList() {
  try {
    allDialogs = await client.getDialogs({ limit: 40 });
    saveLocalCache(null, allDialogs);
    const filter = searchInput.value.trim().toLowerCase();
    const filtered = filter
      ? allDialogs.filter((d) => (d.title || d.name || "").toLowerCase().includes(filter))
      : allDialogs;
    ChatsUI.renderChatList(filtered, activeDialog ? activeDialog.id : null, selectDialog, loadAvatar);
  } catch (e) {
    console.warn("Refresh dialogs error:", e);
  }
}

async function selectDialog(dialog) {
  activeDialog = dialog;
  currentLastMsgId = 0;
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
    ordered.forEach((msg) => {
      currentLastMsgId = Math.max(currentLastMsgId, Number(msg.id) || 0);
      if (msg.out && dialog.readOutboxMaxId !== undefined) {
        msg.isRead = Number(msg.id) <= Number(dialog.readOutboxMaxId);
      }
      ChatsUI.appendMessage(msg, false, loadMessageMedia);
    });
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
    if (sentMsg && sentMsg.id) {
      currentLastMsgId = Math.max(currentLastMsgId, Number(sentMsg.id) || 0);
    }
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