// Модуль отрисовки интерфейса чатов и сообщений
const ChatsUI = {
  getInitials(name) {
    if (!name) return "?";
    const parts = name.trim().split(/\s+/);
    return parts.length > 1
      ? (parts[0][0] + parts[1][0]).toUpperCase()
      : parts[0].slice(0, 2).toUpperCase();
  },

  formatTime(unixSeconds) {
    if (!unixSeconds) return "";
    const d = new Date(unixSeconds * 1000);
    return d.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  },

  renderMe(me) {
    const fullName = [me.firstName, me.lastName].filter(Boolean).join(" ") || "Telegram User";
    document.getElementById("me-name").textContent = fullName;
    document.getElementById("me-username").textContent = me.username ? "@" + me.username : "Online";
    document.getElementById("me-avatar").textContent = this.getInitials(fullName);
  },

  renderChatList(dialogs, activeId, onSelect) {
    const listEl = document.getElementById("chat-list");
    listEl.innerHTML = "";

    if (!dialogs.length) {
      listEl.innerHTML = '<div class="loading-state">No chats found</div>';
      return;
    }

    dialogs.forEach((dialog) => {
      const title = dialog.title || dialog.name || "Unknown";
      const lastMsg = dialog.message;
      const previewText = lastMsg
        ? (lastMsg.message || (lastMsg.media ? "[Media]" : ""))
        : "No messages yet";

      const item = document.createElement("div");
      item.className = "chat-item" + (String(dialog.id) === String(activeId) ? " active" : "");
      item.dataset.id = String(dialog.id);

      const avatar = document.createElement("div");
      avatar.className = "avatar";
      avatar.textContent = this.getInitials(title);

      const info = document.createElement("div");
      info.className = "chat-info";

      const top = document.createElement("div");
      top.className = "chat-top";

      const titleEl = document.createElement("span");
      titleEl.className = "chat-title";
      titleEl.textContent = title;

      const timeEl = document.createElement("span");
      timeEl.className = "chat-time";
      timeEl.textContent = lastMsg ? this.formatTime(lastMsg.date) : "";

      top.append(titleEl, timeEl);

      const bottom = document.createElement("div");
      bottom.className = "chat-bottom";

      const previewEl = document.createElement("span");
      previewEl.className = "chat-preview";
      previewEl.textContent = previewText;

      bottom.append(previewEl);

      if (dialog.unreadCount > 0) {
        const badge = document.createElement("span");
        badge.className = "unread-badge";
        badge.textContent = dialog.unreadCount;
        bottom.append(badge);
      }

      info.append(top, bottom);
      item.append(avatar, info);

      item.addEventListener("click", () => onSelect(dialog));
      listEl.append(item);
    });
  },

  openChatHeader(dialog) {
    const title = dialog.title || dialog.name || "Chat";
    document.getElementById("empty-chat").classList.add("hidden");
    document.getElementById("active-chat").classList.remove("hidden");

    document.getElementById("peer-title").textContent = title;
    document.getElementById("peer-avatar").textContent = this.getInitials(title);
    document.getElementById("peer-subtitle").textContent = dialog.isChannel
      ? "Channel"
      : dialog.isGroup
      ? "Group"
      : "Direct chat";
  },

  renderMessages(messages) {
    const container = document.getElementById("messages-container");
    container.innerHTML = "";

    // GramJS отдает от новых к старым — разворачиваем
    const ordered = [...messages].reverse();
    ordered.forEach((msg) => this.appendMessage(msg, false));
    container.scrollTop = container.scrollHeight;
  },

  appendMessage(msg, scroll = true) {
    const container = document.getElementById("messages-container");
    const text = msg.message || (msg.media ? "[Media attachment]" : "");
    if (!text) return;

    const row = document.createElement("div");
    row.className = "msg-row " + (msg.out ? "out" : "in");

    const bubble = document.createElement("div");
    bubble.className = "msg-bubble";
    bubble.textContent = text;

    const time = document.createElement("span");
    time.className = "msg-time";
    time.textContent = this.formatTime(msg.date);

    row.append(bubble, time);
    container.append(row);

    if (scroll) {
      container.scrollTop = container.scrollHeight;
    }
  },
};