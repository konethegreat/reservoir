(function () {
  const root = document.getElementById("venda-typing");
  if (!root) {
    return;
  }
  const input = root.querySelector("textarea");
  const status = root.querySelector("[data-status]");
  const copyButton = root.querySelector("[data-copy]");

  function insert(text) {
    const start = input.selectionStart;
    const end = input.selectionEnd;
    input.setRangeText(text, start, end, "end");
    input.focus();
    if (status) {
      status.textContent = "Inserted " + text;
    }
  }

  root.querySelectorAll("[data-letter]").forEach(function (button) {
    button.addEventListener("click", function () {
      insert(button.dataset.letter);
    });
  });

  if (copyButton) {
    copyButton.addEventListener("click", async function () {
      try {
        await navigator.clipboard.writeText(input.value);
        if (status) {
          status.textContent = "Copied " + input.value.length + " characters";
        }
      } catch {
        input.select();
        document.execCommand("copy");
        if (status) {
          status.textContent = "Copied using the browser fallback";
        }
      }
    });
  }
})();
