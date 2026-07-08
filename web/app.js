// ---------- operation registry ----------
// Each operation declares its parameters and how to build the backend
// payload; the chips and parameter controls below are rendered from this.
// `preview` returns a CSS filter string approximating the server result,
// used for instant client-side feedback on the source preview.

const OPERATIONS = [
  // Adjust
  {
    id: "brightness", label: "Brightness", icon: "☀️", group: "Adjust",
    params: [{ key: "delta", label: "Amount", type: "range", min: -150, max: 150, step: 1, value: 30 }],
    build: (v) => ({ operation: "brightness", delta: Math.round(v.delta) }),
    preview: (v) => `brightness(${(1 + v.delta / 255).toFixed(3)})`,
  },
  {
    id: "contrast", label: "Contrast", icon: "◐", group: "Adjust",
    params: [{ key: "amount", label: "Amount", type: "range", min: -100, max: 100, step: 1, value: 25 }],
    build: (v) => ({ operation: "contrast", amount: v.amount }),
    preview: (v) => `contrast(${((100 + v.amount) / 100).toFixed(3)})`,
  },
  {
    id: "saturation", label: "Saturation", icon: "🎨", group: "Adjust",
    params: [{ key: "amount", label: "Amount", type: "range", min: -100, max: 100, step: 1, value: 40 }],
    build: (v) => ({ operation: "saturation", amount: v.amount }),
    preview: (v) => `saturate(${((100 + v.amount) / 100).toFixed(3)})`,
  },
  {
    id: "hue_rotate", label: "Hue rotate", icon: "🌈", group: "Adjust",
    params: [{ key: "degrees", label: "Degrees", type: "range", min: 0, max: 360, step: 1, value: 90 }],
    build: (v) => ({ operation: "hue_rotate", degrees: v.degrees }),
    preview: (v) => `hue-rotate(${v.degrees}deg)`,
  },

  // Filters
  {
    id: "grayscale", label: "Grayscale", icon: "⬜", group: "Filters",
    params: [],
    build: () => ({ operation: "grayscale" }),
    preview: () => "grayscale(1)",
  },
  {
    id: "sepia", label: "Sepia", icon: "🟤", group: "Filters",
    params: [],
    build: () => ({ operation: "sepia" }),
    preview: () => "sepia(1)",
  },
  {
    id: "invert", label: "Invert", icon: "🔄", group: "Filters",
    params: [],
    build: () => ({ operation: "invert" }),
    preview: () => "invert(1)",
  },
  {
    id: "blur", label: "Blur", icon: "💧", group: "Filters",
    params: [{ key: "sigma", label: "Sigma", type: "range", min: 0.1, max: 15, step: 0.1, value: 3 }],
    build: (v) => ({ operation: "blur", sigma: v.sigma }),
    preview: (v) => `blur(${v.sigma}px)`,
  },
  {
    id: "sharpen", label: "Sharpen", icon: "🔪", group: "Filters",
    params: [{ key: "amount", label: "Amount", type: "range", min: 0.1, max: 5, step: 0.1, value: 1 }],
    build: (v) => ({ operation: "sharpen", amount: v.amount }),
  },

  // Effects
  {
    id: "pixelate", label: "Pixelate", icon: "🧱", group: "Effects",
    params: [{ key: "block_size", label: "Block size", type: "range", min: 2, max: 64, step: 1, value: 12 }],
    build: (v) => ({ operation: "pixelate", block_size: Math.round(v.block_size) }),
  },
  {
    id: "vignette", label: "Vignette", icon: "🌑", group: "Effects",
    params: [{ key: "strength", label: "Strength", type: "range", min: 0, max: 1, step: 0.05, value: 0.6 }],
    build: (v) => ({ operation: "vignette", strength: v.strength }),
  },
  {
    id: "emboss", label: "Emboss", icon: "🪨", group: "Effects",
    params: [],
    build: () => ({ operation: "emboss" }),
  },
  {
    id: "posterize", label: "Posterize", icon: "🖼️", group: "Effects",
    params: [{ key: "levels", label: "Levels", type: "range", min: 2, max: 16, step: 1, value: 4 }],
    build: (v) => ({ operation: "posterize", levels: Math.round(v.levels) }),
  },
  {
    id: "threshold", label: "Threshold", icon: "⚫", group: "Effects",
    params: [{ key: "level", label: "Level", type: "range", min: 0, max: 255, step: 1, value: 128 }],
    build: (v) => ({ operation: "threshold", level: Math.round(v.level) }),
  },

  // Analyze
  {
    id: "edge_detect", label: "Edge detect", icon: "📐", group: "Analyze",
    params: [],
    build: () => ({ operation: "edge_detect" }),
  },
  {
    id: "histogram_equalization", label: "Equalize histogram", icon: "📊", group: "Analyze",
    params: [],
    build: () => ({ operation: "histogram_equalization" }),
  },

  // Transform
  {
    id: "rotate", label: "Rotate", icon: "🔃", group: "Transform",
    params: [{
      key: "degrees", label: "Angle", type: "select", value: "90",
      options: [["90", "90° clockwise"], ["180", "180°"], ["270", "90° counter-clockwise"]],
    }],
    build: (v) => ({ operation: "rotate", degrees: parseInt(v.degrees, 10) }),
  },
  {
    id: "flip", label: "Flip", icon: "🪞", group: "Transform",
    params: [{
      key: "axis", label: "Axis", type: "select", value: "horizontal",
      options: [["horizontal", "Horizontal (mirror)"], ["vertical", "Vertical"]],
    }],
    build: (v) => ({ operation: "flip", axis: v.axis }),
  },

  // Paint
  {
    id: "flood_fill", label: "Flood fill", icon: "🪣", group: "Paint",
    hint: "Click a point on the preview above to set where the fill starts.",
    params: [
      { key: "x", label: "Start X", type: "number", min: 0, value: 0 },
      { key: "y", label: "Start Y", type: "number", min: 0, value: 0 },
      { key: "color", label: "Fill color", type: "color", value: "#ff2d55" },
      { key: "tolerance", label: "Tolerance %", type: "range", min: 0, max: 100, step: 1, value: 10 },
    ],
    build: (v) => ({
      operation: "flood_fill",
      x: Math.max(0, Math.round(v.x)),
      y: Math.max(0, Math.round(v.y)),
      color: hexToRgb(v.color),
      tolerance: v.tolerance,
    }),
  },
];

const GROUP_ORDER = ["Adjust", "Filters", "Effects", "Analyze", "Transform", "Paint"];

// ---------- element handles ----------

const $ = (id) => document.getElementById(id);
const fileInput = $("file-input");
const dropzone = $("dropzone");
const dropzoneLabel = $("dropzone-label");
const previewWrap = $("preview-wrap");
const canvas = $("preview-canvas");
const ctx = canvas.getContext("2d");
const liveBadge = $("live-badge");
const samplesSection = $("samples-section");
const samplesStrip = $("samples-strip");
const opGroups = $("op-groups");
const paramsEl = $("params");
const runButton = $("run-button");
const runLabel = runButton.querySelector(".run-label");
const spinner = runButton.querySelector(".spinner");
const viewerEmpty = $("viewer-empty");
const viewerActions = $("viewer-actions");
const compare = $("compare");
const compareBefore = $("compare-before");
const compareAfter = $("compare-after");
const compareAfterClip = $("compare-after-clip");
const compareHandle = $("compare-handle");
const resultCaption = $("result-caption");
const chainButton = $("chain-button");
const downloadLink = $("download-link");
const historyGrid = $("history-grid");
const historyCount = $("history-count");
const historyFilter = $("history-filter");
const clearHistoryBtn = $("clear-history");
const toasts = $("toasts");
const themeToggle = $("theme-toggle");

// ---------- state ----------

let selectedFile = null;
let previewImage = null; // decoded Image for redrawing the canvas
let naturalWidth = 0;
let naturalHeight = 0;
let activeOp = OPERATIONS[0];
let historyItems = [];
let lastResult = null;

// Current parameter values, per operation, seeded from defaults.
const paramValues = {};
for (const op of OPERATIONS) {
  paramValues[op.id] = {};
  for (const p of op.params) {
    paramValues[op.id][p.key] = p.type === "range" || p.type === "number" ? Number(p.value) : p.value;
  }
}

// ---------- helpers ----------

function hexToRgb(hex) {
  const value = hex.replace("#", "");
  return [
    parseInt(value.slice(0, 2), 16),
    parseInt(value.slice(2, 4), 16),
    parseInt(value.slice(4, 6), 16),
  ];
}

function prettyOp(name) {
  return name.replace(/_/g, " ");
}

function toast(message, isError = false) {
  const el = document.createElement("div");
  el.className = `toast${isError ? " error" : ""}`;
  el.textContent = message;
  toasts.appendChild(el);
  setTimeout(() => {
    el.classList.add("leaving");
    setTimeout(() => el.remove(), 350);
  }, isError ? 5000 : 2600);
}

// ---------- theme ----------

const savedTheme = localStorage.getItem("imagelab-theme");
if (savedTheme) document.documentElement.dataset.theme = savedTheme;

themeToggle.addEventListener("click", () => {
  const next = document.documentElement.dataset.theme === "light" ? "dark" : "light";
  document.documentElement.dataset.theme = next;
  localStorage.setItem("imagelab-theme", next);
});

// ---------- source image ----------

function redrawPreview() {
  if (!previewImage) return;
  const maxWidth = 380;
  const scale = Math.min(1, maxWidth / naturalWidth);
  canvas.width = Math.max(1, Math.round(naturalWidth * scale));
  canvas.height = Math.max(1, Math.round(naturalHeight * scale));
  ctx.drawImage(previewImage, 0, 0, canvas.width, canvas.height);

  if (activeOp.id === "flood_fill") {
    const v = paramValues.flood_fill;
    const px = (v.x / naturalWidth) * canvas.width;
    const py = (v.y / naturalHeight) * canvas.height;
    ctx.beginPath();
    ctx.arc(px, py, 7, 0, Math.PI * 2);
    ctx.strokeStyle = "#ffffff";
    ctx.lineWidth = 3;
    ctx.stroke();
    ctx.beginPath();
    ctx.arc(px, py, 7, 0, Math.PI * 2);
    ctx.strokeStyle = v.color;
    ctx.lineWidth = 1.5;
    ctx.stroke();
  }
}

function updateLivePreview() {
  const css = activeOp.preview ? activeOp.preview(paramValues[activeOp.id]) : null;
  canvas.style.filter = css || "none";
  liveBadge.hidden = !css || !previewImage;
}

function loadFile(file) {
  if (!file || !file.type.startsWith("image/")) {
    if (file) toast("That doesn't look like an image file.", true);
    return;
  }
  selectedFile = file;
  dropzoneLabel.textContent = file.name;

  const url = URL.createObjectURL(file);
  const img = new Image();
  img.onload = () => {
    previewImage = img;
    naturalWidth = img.naturalWidth;
    naturalHeight = img.naturalHeight;
    previewWrap.hidden = false;
    redrawPreview();
    updateLivePreview();
    URL.revokeObjectURL(url);
  };
  img.onerror = () => {
    URL.revokeObjectURL(url);
    toast("Could not decode that image.", true);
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

// Paste an image from the clipboard anywhere on the page.
document.addEventListener("paste", (e) => {
  const item = [...(e.clipboardData?.items || [])].find((i) => i.type.startsWith("image/"));
  if (!item) return;
  const file = item.getAsFile();
  if (file) {
    loadFile(new File([file], `pasted-${Date.now()}.png`, { type: file.type }));
    toast("Image pasted from clipboard.");
  }
});

canvas.addEventListener("click", (e) => {
  if (activeOp.id !== "flood_fill" || !previewImage) return;
  const rect = canvas.getBoundingClientRect();
  const x = Math.round(((e.clientX - rect.left) / rect.width) * naturalWidth);
  const y = Math.round(((e.clientY - rect.top) / rect.height) * naturalHeight);
  paramValues.flood_fill.x = Math.min(Math.max(x, 0), naturalWidth - 1);
  paramValues.flood_fill.y = Math.min(Math.max(y, 0), naturalHeight - 1);
  renderParams();
  redrawPreview();
});

// ---------- samples ----------

async function loadSamples() {
  try {
    const res = await fetch("/api/samples");
    if (!res.ok) return;
    const names = await res.json();
    if (!names.length) return;
    samplesSection.hidden = false;
    samplesStrip.innerHTML = "";
    for (const name of names) {
      const url = `/samples/${encodeURIComponent(name)}`;
      const btn = document.createElement("button");
      btn.className = "sample-thumb";
      btn.title = name;
      btn.innerHTML = `<img src="${url}" alt="${name}" loading="lazy" />`;
      btn.addEventListener("click", async () => {
        try {
          const blob = await (await fetch(url)).blob();
          loadFile(new File([blob], name, { type: blob.type || "image/png" }));
        } catch {
          toast("Could not load that sample.", true);
        }
      });
      samplesStrip.appendChild(btn);
    }
  } catch {
    /* samples are optional */
  }
}

// ---------- operations & params ----------

function renderOps() {
  opGroups.innerHTML = "";
  for (const group of GROUP_ORDER) {
    const ops = OPERATIONS.filter((op) => op.group === group);
    if (!ops.length) continue;

    const label = document.createElement("p");
    label.className = "op-group-label";
    label.textContent = group;
    opGroups.appendChild(label);

    const grid = document.createElement("div");
    grid.className = "op-grid";
    for (const op of ops) {
      const chip = document.createElement("button");
      chip.className = `op-chip${op === activeOp ? " active" : ""}`;
      chip.innerHTML = `<span>${op.icon}</span>${op.label}`;
      chip.addEventListener("click", () => {
        activeOp = op;
        renderOps();
        renderParams();
        redrawPreview();
        updateLivePreview();
      });
      grid.appendChild(chip);
    }
    opGroups.appendChild(grid);
  }
}

function renderParams() {
  const values = paramValues[activeOp.id];
  paramsEl.innerHTML = "";
  paramsEl.hidden = activeOp.params.length === 0 && !activeOp.hint;
  if (paramsEl.hidden) return;

  if (activeOp.hint) {
    const hint = document.createElement("p");
    hint.className = "hint";
    hint.textContent = activeOp.hint;
    paramsEl.appendChild(hint);
  }

  for (const p of activeOp.params) {
    const label = document.createElement("label");
    const caption = document.createElement("span");
    caption.textContent = p.label;
    label.appendChild(caption);

    let input;
    if (p.type === "select") {
      input = document.createElement("select");
      for (const [val, text] of p.options) {
        const opt = document.createElement("option");
        opt.value = val;
        opt.textContent = text;
        input.appendChild(opt);
      }
      input.value = values[p.key];
    } else {
      input = document.createElement("input");
      input.type = p.type;
      if (p.min !== undefined) input.min = p.min;
      if (p.max !== undefined) input.max = p.max;
      if (p.step !== undefined) input.step = p.step;
      input.value = values[p.key];
    }
    label.appendChild(input);

    let valueEl = null;
    if (p.type === "range") {
      valueEl = document.createElement("span");
      valueEl.className = "param-value";
      valueEl.textContent = values[p.key];
      label.appendChild(valueEl);
    }

    input.addEventListener("input", () => {
      values[p.key] =
        p.type === "range" || p.type === "number" ? Number(input.value) : input.value;
      if (valueEl) valueEl.textContent = input.value;
      if (activeOp.id === "flood_fill") redrawPreview();
      updateLivePreview();
    });

    paramsEl.appendChild(label);
  }
}

// ---------- compare slider ----------

let comparePos = 50;

function setComparePos(pct) {
  comparePos = Math.min(100, Math.max(0, pct));
  compareAfterClip.style.clipPath = `inset(0 ${100 - comparePos}% 0 0)`;
  compareHandle.style.left = `${comparePos}%`;
  compareHandle.setAttribute("aria-valuenow", Math.round(comparePos));
}

function compareposFromEvent(e) {
  const rect = compare.getBoundingClientRect();
  return ((e.clientX - rect.left) / rect.width) * 100;
}

let draggingCompare = false;
compare.addEventListener("pointerdown", (e) => {
  draggingCompare = true;
  compare.setPointerCapture(e.pointerId);
  setComparePos(compareposFromEvent(e));
});
compare.addEventListener("pointermove", (e) => {
  if (draggingCompare) setComparePos(compareposFromEvent(e));
});
["pointerup", "pointercancel"].forEach((evt) =>
  compare.addEventListener(evt, () => (draggingCompare = false))
);
compareHandle.addEventListener("keydown", (e) => {
  if (e.key === "ArrowLeft") setComparePos(comparePos - 4);
  else if (e.key === "ArrowRight") setComparePos(comparePos + 4);
  else return;
  e.preventDefault();
});

function showResult(item) {
  lastResult = item;
  viewerEmpty.hidden = true;
  compare.hidden = false;
  viewerActions.hidden = false;
  compareBefore.src = item.input_url;
  compareAfter.src = item.output_url;
  downloadLink.href = item.output_url;
  downloadLink.setAttribute("download", `imagelab-${item.operation}.png`);
  resultCaption.textContent = `${prettyOp(item.operation)} · ${new Date(item.timestamp).toLocaleString()} — drag the divider to compare.`;
  setComparePos(50);
}

chainButton.addEventListener("click", async () => {
  if (!lastResult) return;
  try {
    const blob = await (await fetch(lastResult.output_url)).blob();
    loadFile(new File([blob], `chained-${lastResult.operation}.png`, { type: "image/png" }));
    toast("Result loaded as the new source — stack another operation!");
    window.scrollTo({ top: 0, behavior: "smooth" });
  } catch {
    toast("Could not reload the result.", true);
  }
});

// ---------- run ----------

function setRunning(running) {
  runButton.disabled = running || !selectedFile;
  spinner.hidden = !running;
  runLabel.textContent = running ? "Processing…" : "Run";
}

async function run() {
  if (!selectedFile || !spinner.hidden) return;

  setRunning(true);
  const formData = new FormData();
  formData.append("image", selectedFile, selectedFile.name);
  formData.append("params", JSON.stringify(activeOp.build(paramValues[activeOp.id])));

  try {
    const res = await fetch("/api/process", { method: "POST", body: formData });
    if (!res.ok) {
      throw new Error((await res.text()) || `Request failed with ${res.status}`);
    }
    const item = await res.json();
    showResult(item);
    toast(`Done: ${prettyOp(item.operation)}`);
    await loadHistory();
  } catch (err) {
    toast(`Error: ${err.message}`, true);
  } finally {
    setRunning(false);
  }
}

runButton.addEventListener("click", run);
document.addEventListener("keydown", (e) => {
  if ((e.ctrlKey || e.metaKey) && e.key === "Enter") {
    e.preventDefault();
    run();
  }
});

// ---------- history ----------

function renderHistory() {
  const filter = historyFilter.value;
  const items = filter ? historyItems.filter((i) => i.operation === filter) : historyItems;

  historyCount.textContent = historyItems.length;
  clearHistoryBtn.hidden = historyItems.length === 0;

  if (items.length === 0) {
    historyGrid.innerHTML = `<p class="empty">${
      historyItems.length === 0
        ? "No runs yet — process an image to start building history."
        : "No runs match this filter."
    }</p>`;
    return;
  }

  historyGrid.innerHTML = "";
  for (const item of items) {
    const card = document.createElement("div");
    card.className = "history-item";
    card.title = "Click to view in the comparison panel";
    card.innerHTML = `
      <img src="${item.output_url}" alt="${item.operation}" loading="lazy" />
      <div class="meta">
        <span class="op">${prettyOp(item.operation)}</span>
        <span class="time">${new Date(item.timestamp).toLocaleString()}</span>
      </div>
      <button class="delete" title="Delete this run" aria-label="Delete this run">✕</button>`;

    card.addEventListener("click", () => {
      showResult(item);
      compare.scrollIntoView({ behavior: "smooth", block: "center" });
    });
    card.querySelector(".delete").addEventListener("click", async (e) => {
      e.stopPropagation();
      try {
        const res = await fetch(`/api/history/${item.id}`, { method: "DELETE" });
        if (!res.ok && res.status !== 404) throw new Error(`status ${res.status}`);
        toast("Run deleted.");
        await loadHistory();
      } catch (err) {
        toast(`Could not delete: ${err.message}`, true);
      }
    });

    historyGrid.appendChild(card);
  }
}

function updateHistoryFilterOptions() {
  const current = historyFilter.value;
  const ops = [...new Set(historyItems.map((i) => i.operation))].sort();
  historyFilter.innerHTML = '<option value="">All operations</option>';
  for (const op of ops) {
    const opt = document.createElement("option");
    opt.value = op;
    opt.textContent = prettyOp(op);
    historyFilter.appendChild(opt);
  }
  if (ops.includes(current)) historyFilter.value = current;
}

async function loadHistory() {
  try {
    const res = await fetch("/api/history");
    if (!res.ok) return;
    historyItems = await res.json();
    updateHistoryFilterOptions();
    renderHistory();
  } catch {
    /* leave the current view */
  }
}

historyFilter.addEventListener("change", renderHistory);

clearHistoryBtn.addEventListener("click", async () => {
  if (!confirm(`Delete all ${historyItems.length} runs and their images?`)) return;
  try {
    const res = await fetch("/api/history", { method: "DELETE" });
    if (!res.ok) throw new Error(`status ${res.status}`);
    toast("History cleared.");
    await loadHistory();
  } catch (err) {
    toast(`Could not clear history: ${err.message}`, true);
  }
});

// ---------- boot ----------

renderOps();
renderParams();
loadSamples();
loadHistory();
