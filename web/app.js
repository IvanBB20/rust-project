const fileInput = document.getElementById("file-input");
const dropzone = document.getElementById("dropzone");
const dropzoneLabel = document.getElementById("dropzone-label");
const canvas = document.getElementById("preview-canvas");
const ctx = canvas.getContext("2d");
const operationSelect = document.getElementById("operation-select");
const runButton = document.getElementById("run-button");
const statusEl = document.getElementById("status");
const resultInput = document.getElementById("result-input");
const resultOutput = document.getElementById("result-output");
const historyGrid = document.getElementById("history-grid");

const floodX = document.getElementById("flood-x");
const floodY = document.getElementById("flood-y");
const floodColor = document.getElementById("flood-color");
const floodTolerance = document.getElementById("flood-tolerance");
const floodToleranceValue = document.getElementById("flood-tolerance-value");
const brightnessDelta = document.getElementById("brightness-delta");
const brightnessDeltaValue = document.getElementById("brightness-delta-value");
const blurSigma = document.getElementById("blur-sigma");
const blurSigmaValue = document.getElementById("blur-sigma-value");

let selectedFile = null;
let naturalWidth = 0;
let naturalHeight = 0;

const paramPanels = {
  flood_fill: document.getElementById("params-flood_fill"),
  brightness: document.getElementById("params-brightness"),
  blur: document.getElementById("params-blur"),
};

function updateParamVisibility() {
  const op = operationSelect.value;
  for (const [key, el] of Object.entries(paramPanels)) {
    el.hidden = key !== op;
  }
}

function hexToRgb(hex) {
  const value = hex.replace("#", "");
  return [
    parseInt(value.slice(0, 2), 16),
    parseInt(value.slice(2, 4), 16),
    parseInt(value.slice(4, 6), 16),
  ];
}

function loadFile(file) {
  if (!file) return;
  selectedFile = file;
  dropzoneLabel.textContent = file.name;

  const url = URL.createObjectURL(file);
  const img = new Image();
  img.onload = () => {
    naturalWidth = img.naturalWidth;
    naturalHeight = img.naturalHeight;

    const maxWidth = 380;
    const scale = Math.min(1, maxWidth / naturalWidth);
    canvas.width = naturalWidth * scale;
    canvas.height = naturalHeight * scale;
    canvas.hidden = false;
    ctx.drawImage(img, 0, 0, canvas.width, canvas.height);

    URL.revokeObjectURL(url);
  };
  img.src = url;

  runButton.disabled = false;
}

fileInput.addEventListener("change", () => loadFile(fileInput.files[0]));

["dragover", "dragenter"].forEach((evt) =>
  dropzone.addEventListener(evt, (e) => {
    e.preventDefault();
    dropzone.classList.add("dragover");
  })
);
["dragleave", "drop"].forEach((evt) =>
  dropzone.addEventListener(evt, (e) => {
    e.preventDefault();
    dropzone.classList.remove("dragover");
  })
);
dropzone.addEventListener("drop", (e) => {
  const file = e.dataTransfer.files[0];
  if (file) loadFile(file);
});

canvas.addEventListener("click", (e) => {
  if (operationSelect.value !== "flood_fill") return;
  const rect = canvas.getBoundingClientRect();
  const scaleX = naturalWidth / rect.width;
  const scaleY = naturalHeight / rect.height;
  floodX.value = Math.round((e.clientX - rect.left) * scaleX);
  floodY.value = Math.round((e.clientY - rect.top) * scaleY);
});

operationSelect.addEventListener("change", updateParamVisibility);
updateParamVisibility();

floodTolerance.addEventListener("input", () => {
  floodToleranceValue.textContent = floodTolerance.value;
});
brightnessDelta.addEventListener("input", () => {
  brightnessDeltaValue.textContent = brightnessDelta.value;
});
blurSigma.addEventListener("input", () => {
  blurSigmaValue.textContent = blurSigma.value;
});

function buildParams() {
  const op = operationSelect.value;
  switch (op) {
    case "flood_fill":
      return {
        operation: "flood_fill",
        x: parseInt(floodX.value, 10),
        y: parseInt(floodY.value, 10),
        color: hexToRgb(floodColor.value),
        tolerance: parseFloat(floodTolerance.value),
      };
    case "brightness":
      return { operation: "brightness", delta: parseInt(brightnessDelta.value, 10) };
    case "blur":
      return { operation: "blur", sigma: parseFloat(blurSigma.value) };
    default:
      return { operation: op };
  }
}

async function loadHistory() {
  const res = await fetch("/api/history");
  if (!res.ok) return;
  const items = await res.json();

  if (items.length === 0) {
    historyGrid.innerHTML = '<p class="empty">No runs yet &mdash; process an image to start building history.</p>';
    return;
  }

  historyGrid.innerHTML = items
    .map(
      (item) => `
      <div class="history-item">
        <img src="${item.output_url}" alt="${item.operation}" loading="lazy" />
        <div class="meta">
          <span class="op">${item.operation.replace(/_/g, " ")}</span>
          <span class="time">${new Date(item.timestamp).toLocaleString()}</span>
        </div>
      </div>`
    )
    .join("");
}

runButton.addEventListener("click", async () => {
  if (!selectedFile) return;

  runButton.disabled = true;
  statusEl.textContent = "Processing...";

  const formData = new FormData();
  formData.append("image", selectedFile, selectedFile.name);
  formData.append("params", JSON.stringify(buildParams()));

  try {
    const res = await fetch("/api/process", { method: "POST", body: formData });
    if (!res.ok) {
      const message = await res.text();
      throw new Error(message || `Request failed with ${res.status}`);
    }
    const item = await res.json();

    resultInput.src = item.input_url;
    resultOutput.src = item.output_url;
    statusEl.textContent = `Done: ${item.operation.replace(/_/g, " ")}`;

    await loadHistory();
  } catch (err) {
    statusEl.textContent = `Error: ${err.message}`;
  } finally {
    runButton.disabled = false;
  }
});

loadHistory();
