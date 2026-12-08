// Модуль управления 5 ячейками ввода кода
function setupOtpInputs(digits, onComplete) {
  digits.forEach((input, index) => {
    input.addEventListener("input", (e) => {
      const val = e.target.value.replace(/\D/g, "");
      e.target.value = val ? val[0] : "";

      if (val && index < digits.length - 1) {
        digits[index + 1].focus();
      }

      const fullCode = Array.from(digits).map(i => i.value).join("");
      if (fullCode.length === digits.length) {
        onComplete(fullCode);
      }
    });

    input.addEventListener("keydown", (e) => {
      if (e.key === "Backspace" && !input.value && index > 0) {
        digits[index - 1].focus();
      }
    });

    input.addEventListener("paste", (e) => {
      e.preventDefault();
      const pasteData = (e.clipboardData || window.clipboardData).getData("text").replace(/\D/g, "");
      if (!pasteData) return;

      pasteData.slice(0, digits.length).split("").forEach((char, i) => {
        if (digits[i]) digits[i].value = char;
      });

      const nextIndex = Math.min(pasteData.length, digits.length - 1);
      digits[nextIndex].focus();

      const fullCode = Array.from(digits).map(i => i.value).join("");
      if (fullCode.length === digits.length) {
        onComplete(fullCode);
      }
    });
  });
}