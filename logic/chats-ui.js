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

  setAvatarImage(avatarEl, imageUrl) {
    if (!imageUrl) return;
    avatarEl.innerHTML = "";
    const img = document.createElement("img");
    img.className = "avatar-img";
    img.src = imageUrl;
    img.alt = "Avatar";
    avatarEl.appendChild(img);
  },

  renderMe(me, avatarUrl = null) {
    const fullName = [me.firstName, me.lastName].filter(Boolean).join(" ") || "Telegram User";
    document.getElementById("me-name").textContent = fullName;
    document.getElementById("me-username").textContent = me.username ? "@" + me.username : "Online";
    const avatarEl = document.getElementById("me-avatar");
    avatarEl.textContent = this.getInitials(fullName);
    if (avatarUrl) this.setAvatarImage(avatarEl, avatarUrl);
  },

  renderChatList(dialogs, activeId, onSelect, onAvatarNeeded) {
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

      if (typeof onAvatarNeeded === "function") {
        onAvatarNeeded(dialog.entity, avatar);
      }

      item.addEventListener("click", () => onSelect(dialog));
      listEl.append(item);
    });
  },

  openChatHeader(dialog, avatarUrl = null) {
    const title = dialog.title || dialog.name || "Chat";
    document.getElementById("empty-chat").classList.add("hidden");
    document.getElementById("active-chat").classList.remove("hidden");

    const container = document.getElementById("messages-container");
    const isChannel = Boolean(dialog.isChannel && !dialog.isGroup);
    container.classList.toggle("is-channel", isChannel);

    const titleEl = document.getElementById("peer-title");
    titleEl.textContent = title;
    const headerAvatar = document.getElementById("peer-avatar");
    headerAvatar.textContent = this.getInitials(title);
    if (avatarUrl) this.setAvatarImage(headerAvatar, avatarUrl);

    // Проверка статуса «В сети» для фиолетового сияния
    const isOnline = Boolean(
      dialog.entity &&
      dialog.entity.status &&
      dialog.entity.status.className === "UserStatusOnline"
    );
    titleEl.classList.toggle("is-online", isOnline);

    const subEl = document.getElementById("peer-subtitle");
    if (isOnline) {
      subEl.textContent = "online";
      subEl.classList.add("is-online");
    } else {
      subEl.classList.remove("is-online");
      subEl.textContent = isChannel
        ? "Channel"
        : dialog.isGroup
        ? "Group"
        : "Direct chat";
    }
  },

  renderMessages(messages) {
    const container = document.getElementById("messages-container");
    container.innerHTML = "";

    // GramJS отдает от новых к старым — разворачиваем
    const ordered = [...messages].reverse();
    ordered.forEach((msg) => this.appendMessage(msg, false));
    container.scrollTop = container.scrollHeight;
  },

  appendMessage(msg, scroll = true, onMediaNeeded = null) {
    const container = document.getElementById("messages-container");
    const text = (msg.message || "").trim();
    const hasMedia = Boolean(msg.media);

    // Не рендерим пустые сообщения
    if (!text && !hasMedia) return;

    // Железная защита от дубликатов
    if (msg.id && container.querySelector(`.msg-row[data-msg-id="${msg.id}"]`)) {
      return;
    }

    const row = document.createElement("div");
    row.className = "msg-row " + (msg.out ? "out" : "in");
    if (msg.id) row.dataset.msgId = String(msg.id);

    const bubble = document.createElement("div");
    bubble.className = "msg-bubble";

    if (hasMedia) {
      const mediaWrap = document.createElement("div");
      mediaWrap.className = "msg-media-wrap";
      bubble.append(mediaWrap);

      if (typeof onMediaNeeded === "function") {
        onMediaNeeded(msg, mediaWrap, () => {
          if (scroll) container.scrollTop = container.scrollHeight;
        }, () => {
          // Если медиа не загрузилось и текста нет — убираем строку
          mediaWrap.remove();
          if (!text) row.remove();
        });
      }
    }

    if (text) {
      const textSpan = document.createElement("div");
      textSpan.textContent = text;
      bubble.append(textSpan);
    }

      // Нижняя строка: эмоции слева, время и статус справа на одной высоте
    const footer = document.createElement("div");
    footer.className = "msg-bubble-footer";

    const reactionsWrap = document.createElement("div");
    reactionsWrap.className = "msg-reactions-wrap";

    if (msg.reactions && msg.reactions.results && msg.reactions.results.length > 0) {
      msg.reactions.results.forEach((r) => {
        const emoji = r.reaction ? (r.reaction.emoticon || "❤️") : null;
        if (!emoji) return;

        const pill = document.createElement("div");
        pill.className = "msg-reaction-pill";

        const emojiSpan = document.createElement("span");
        emojiSpan.className = "reaction-emoji";
        emojiSpan.textContent = emoji;

        const countSpan = document.createElement("span");
        countSpan.className = "reaction-count";
        countSpan.textContent = r.count;

        pill.append(emojiSpan, countSpan);
        reactionsWrap.append(pill);
      });
    }

    const meta = document.createElement("div");
    meta.className = "msg-bubble-meta";

    const timeSpan = document.createElement("span");
    timeSpan.className = "msg-bubble-time";
    timeSpan.textContent = this.formatTime(msg.date);
    meta.append(timeSpan);

    if (msg.out) {
      const statusIcon = document.createElement("img");
      statusIcon.className = "msg-status-icon";
      const isRead = typeof msg.isRead === "boolean" ? msg.isRead : Boolean(msg.read);
      statusIcon.src = isRead ? "../assets/icons/view-on.png" : "../assets/icons/view-off.png";
      statusIcon.alt = isRead ? "Read" : "Sent";
      statusIcon.onerror = () => { statusIcon.style.display = "none"; };
      meta.append(statusIcon);
    }

    footer.append(reactionsWrap, meta);
    bubble.append(footer);
    row.append(bubble);
    container.append(row);

    if (scroll) {
      container.scrollTop = container.scrollHeight;
    }
  },
};