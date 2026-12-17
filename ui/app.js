/* ==========================================================================
   Clinic Offline Manager — Shared Frontend (Zero External Dependencies)
   Supports BOTH:
     - Option A: Go + Pure-Go SQLite (HTTP API /api/...)
     - Option B: Tauri v2 + Rust SQLite (window.__TAURI_INTERNALS__.invoke)
   ========================================================================== */

(function () {
  "use strict";

  const isTauri = Boolean(window.__TAURI_INTERNALS__ && typeof window.__TAURI_INTERNALS__.invoke === "function");

  async function invokeBackend(cmd, payload = {}) {
    if (isTauri) {
      return await window.__TAURI_INTERNALS__.invoke(cmd, payload);
    }
    const res = await fetch("/api/" + cmd, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(payload),
    });
    const text = await res.text();
    let data = null;
    try {
      data = text ? JSON.parse(text) : null;
    } catch (_) {
      data = { error: text };
    }
    if (!res.ok) {
      throw new Error((data && data.error) || ("Lỗi hệ thống (" + res.status + ")"));
    }
    return data;
  }

  // -------------------- Vietnamese Normalization & Helpers --------------------
  function normalizeVi(str) {
    return String(str || "")
      .normalize("NFD")
      .replace(/[\u0300-\u036f]/g, "")
      .replace(/đ/g, "d")
      .replace(/Đ/g, "D")
      .toLowerCase()
      .replace(/\s+/g, " ")
      .trim();
  }

  function escapeHtml(str) {
    return String(str == null ? "" : str)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  function formatDisplayDate(isoDate) {
    if (!isoDate) return "";
    const parts = String(isoDate).split("-");
    if (parts.length !== 3) return isoDate;
    return parts[2] + "/" + parts[1] + "/" + parts[0];
  }

  function todayISO() {
    const d = new Date();
    const y = d.getFullYear();
    const m = String(d.getMonth() + 1).padStart(2, "0");
    const day = String(d.getDate()).padStart(2, "0");
    return `${y}-${m}-${day}`;
  }

  function currentMonthISO() {
    return todayISO().slice(0, 7);
  }

  function debounce(fn, ms) {
    let timer = null;
    return function (...args) {
      clearTimeout(timer);
      timer = setTimeout(() => fn.apply(this, args), ms);
    };
  }

  function showToast(msg, type = "success") {
    const container = document.getElementById("toastContainer");
    const el = document.createElement("div");
    el.className = "toast " + type;
    el.textContent = msg;
    container.appendChild(el);
    setTimeout(() => {
      el.remove();
    }, 3400);
  }

  function highlightText(rawText, searchTerm) {
    const safe = escapeHtml(rawText);
    const term = (searchTerm || "").trim();
    if (!term) return safe;
    const words = term.split(/\s+/).filter(Boolean);
    if (!words.length) return safe;
    // Simple accent-preserving substring highlight for exact/case-insensitive terms
    let out = safe;
    for (const w of words) {
      const esc = w.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
      try {
        out = out.replace(new RegExp("(" + esc + ")", "gi"), "<mark>$1</mark>");
      } catch (_) {}
    }
    return out;
  }

  // -------------------- Application State --------------------
  const state = {
    locations: [],       // { id, name, name_norm, category }
    medicines: [],       // { id, name, name_norm, is_active }
    combos: [],          // { id, name, items: [{ medicine_name, quantity }], sort_order }
    symptomKeywords: [], // { id, kind, label, category, sort_order, is_auto }
    page: 1,
    pageSize: 50,
    totalVisits: 0,
    visits: [],
    lastReportRows: [],
    isSubmitting: false,
    examineAutoFilled: false,
  };

  // -------------------- Tab Navigation --------------------
  function switchToTab(targetId) {
    const buttons = document.querySelectorAll(".tab-btn");
    const panels = document.querySelectorAll(".tab-panel");
    buttons.forEach((b) => b.classList.toggle("active", b.getAttribute("data-tab") === targetId));
    panels.forEach((p) => p.classList.toggle("active", p.id === targetId));
    if (targetId === "tab-drugs") loadRecentImports();
    if (targetId === "tab-reports") loadMonthlyOrYearlyReport();
    if (targetId === "tab-settings") {
      loadSystemInfo();
      renderMedicinesTable();
      renderCombosTable();
    }
  }

  function initTabs() {
    document.querySelectorAll(".tab-btn").forEach((btn) => {
      btn.addEventListener("click", () => switchToTab(btn.getAttribute("data-tab")));
    });
  }

  // -------------------- Autocomplete: Address (104 Pre-2025 Locations) --------------------
  function attachAddressAutocomplete(inputEl, dropdownEl) {
    let selectedIdx = -1;
    let filtered = [];

    function render(query) {
      const q = normalizeVi(query);
      filtered = q
        ? state.locations.filter((l) => l.name_norm.includes(q)).slice(0, 30)
        : state.locations.slice(0, 30);
      selectedIdx = -1;
      if (!filtered.length) {
        dropdownEl.classList.add("hidden");
        return;
      }
      dropdownEl.innerHTML = filtered
        .map((loc, idx) => `<div class="dropdown-item" data-idx="${idx}">${escapeHtml(loc.name)}</div>`)
        .join("");
      dropdownEl.classList.remove("hidden");
    }

    function pick(idx) {
      if (filtered[idx]) {
        inputEl.value = filtered[idx].name;
      }
      dropdownEl.classList.add("hidden");
    }

    inputEl.addEventListener("focus", () => {
      if (inputEl.value === "Không") inputEl.select();
      render(inputEl.value === "Không" ? "" : inputEl.value);
    });

    inputEl.addEventListener("input", () => render(inputEl.value));

    inputEl.addEventListener("keydown", (e) => {
      if (dropdownEl.classList.contains("hidden")) return;
      const items = dropdownEl.querySelectorAll(".dropdown-item");
      if (e.key === "ArrowDown") {
        e.preventDefault();
        selectedIdx = (selectedIdx + 1) % items.length;
        items.forEach((el, i) => el.classList.toggle("selected", i === selectedIdx));
        if (items[selectedIdx]) items[selectedIdx].scrollIntoView({ block: "nearest" });
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        selectedIdx = (selectedIdx - 1 + items.length) % items.length;
        items.forEach((el, i) => el.classList.toggle("selected", i === selectedIdx));
        if (items[selectedIdx]) items[selectedIdx].scrollIntoView({ block: "nearest" });
      } else if (e.key === "Enter" && selectedIdx >= 0) {
        e.preventDefault();
        pick(selectedIdx);
      } else if (e.key === "Escape") {
        dropdownEl.classList.add("hidden");
      }
    });

    dropdownEl.addEventListener("mousedown", (e) => {
      const item = e.target.closest(".dropdown-item");
      if (!item) return;
      e.preventDefault();
      pick(Number(item.dataset.idx));
    });

    document.addEventListener("click", (e) => {
      if (e.target !== inputEl && !dropdownEl.contains(e.target)) {
        dropdownEl.classList.add("hidden");
      }
    });
  }

  // -------------------- Structured Drug Row Builder (Select + Number) --------------------
  // Matches "Drug x 15" (space before x) OR compact "PTUx50" (digit directly after x), without splitting "Nolvadex 20"
  const DRUG_PARSE_GLOBAL_RE = /([^\n]+?)(?:\s+x\s*|\s*x(?=\d))(\d+)(?:\s*(?:viên|vien|gói|goi|chai|cuộn|cuon|tuýp|tuyp|ống|ong|hộp|hop|lọ|lo|v)\b)?/gi;

  function cleanSpaces(str) {
    return String(str || "").replace(/\s+/g, " ").trim();
  }

  function findCanonicalMedicineName(rawName) {
    const cleaned = cleanSpaces(rawName);
    const norm = normalizeVi(cleaned);
    const found = state.medicines.find((m) => m.name_norm === norm);
    return found ? found.name : cleaned;
  }

  function parseDrugsTextToItems(rawText) {
    const items = [];
    const extraNotes = [];
    const lines = String(rawText || "").replace(/\r\n/g, "\n").split("\n");
    for (const rawLine of lines) {
      const line = rawLine.trim();
      if (!line || line.toLowerCase() === "không" || line.toLowerCase() === "khong" || line.toLowerCase() === "k") {
        continue;
      }
      let matchedAny = false;
      DRUG_PARSE_GLOBAL_RE.lastIndex = 0;
      let m;
      while ((m = DRUG_PARSE_GLOBAL_RE.exec(line)) !== null) {
        const rawMed = m[1].replace(/^[\s,;:\-\/\.\+]+/, "");
        const medName = findCanonicalMedicineName(rawMed);
        const qty = parseInt(m[2], 10);
        if (medName && qty > 0 && normalizeVi(medName) !== "khong" && normalizeVi(medName) !== "k") {
          items.push({ name: medName, quantity: qty });
          matchedAny = true;
        }
      }
      if (!matchedAny) {
        extraNotes.push(line);
      }
    }
    return { items, extraNotes };
  }

  function buildMedicineOptionsHtml(selectedName) {
    const canonicalSelected = selectedName ? findCanonicalMedicineName(selectedName) : "";
    const selectedNorm = normalizeVi(canonicalSelected);
    let hasMatch = false;

    const options = [`<option value="">-- Chọn thuốc --</option>`];
    state.medicines.forEach((m) => {
      if (m.is_active === 0) return;
      const isSel = selectedNorm && m.name_norm === selectedNorm;
      if (isSel) hasMatch = true;
      options.push(`<option value="${escapeHtml(m.name)}" ${isSel ? "selected" : ""}>${escapeHtml(m.name)}</option>`);
    });

    if (canonicalSelected && !hasMatch) {
      options.push(`<option value="${escapeHtml(canonicalSelected)}" selected>${escapeHtml(canonicalSelected)} (ngoài danh mục)</option>`);
    }
    options.push(`<option value="__custom__">+ Tự nhập tên thuốc khác...</option>`);
    return options.join("");
  }

  function addDrugRow(containerEl, initialName = "", initialQty = "") {
    const row = document.createElement("div");
    row.className = "drug-row";
    row.innerHTML = `
      <div class="drug-row-med-wrap">
        <select class="drug-row-select">${buildMedicineOptionsHtml(initialName)}</select>
        <input type="text" class="drug-row-custom hidden" placeholder="Nhập tên thuốc mới..." />
      </div>
      <input type="number" class="drug-row-qty" min="1" step="1" placeholder="SL" value="${initialQty ? escapeHtml(initialQty) : ""}" />
      <button type="button" class="btn-remove-drug" title="Xóa dòng này">&times;</button>
    `;

    const sel = row.querySelector(".drug-row-select");
    const customInput = row.querySelector(".drug-row-custom");
    const qtyInput = row.querySelector(".drug-row-qty");

    sel.addEventListener("change", () => {
      const isCustom = sel.value === "__custom__";
      customInput.classList.toggle("hidden", !isCustom);
      if (isCustom) {
        customInput.focus();
      } else if (sel.value && !qtyInput.value) {
        qtyInput.focus();
      }
    });

    row.querySelector(".btn-remove-drug").addEventListener("click", () => {
      row.remove();
      if (!containerEl.querySelector(".drug-row")) {
        addDrugRow(containerEl);
      }
    });

    containerEl.appendChild(row);
    return row;
  }

  function resetDrugRows(containerEl) {
    containerEl.innerHTML = "";
    addDrugRow(containerEl);
  }

  function setDrugRowsFromText(containerEl, rawText, extraNoteWrapEl, extraNoteInputEl) {
    containerEl.innerHTML = "";
    const { items, extraNotes } = parseDrugsTextToItems(rawText);
    if (items.length) {
      items.forEach((it) => addDrugRow(containerEl, it.name, it.quantity));
    } else {
      addDrugRow(containerEl);
    }
    if (extraNoteWrapEl && extraNoteInputEl) {
      if (extraNotes.length) {
        extraNoteInputEl.value = extraNotes.join("; ");
        extraNoteWrapEl.classList.remove("hidden");
      } else {
        extraNoteInputEl.value = "";
        extraNoteWrapEl.classList.add("hidden");
      }
    }
  }

  function serializeDrugRows(containerEl, extraNoteInputEl, emptyFallback = "Không") {
    const lines = [];
    const rows = containerEl.querySelectorAll(".drug-row");
    for (const row of rows) {
      const sel = row.querySelector(".drug-row-select");
      const customInput = row.querySelector(".drug-row-custom");
      const qtyInput = row.querySelector(".drug-row-qty");
      let medName = sel.value === "__custom__" ? cleanSpaces(customInput.value) : cleanSpaces(sel.value);
      const qty = parseInt(qtyInput.value, 10);
      if (!medName) continue;
      if (!qty || qty <= 0) {
        return { error: `Vui lòng nhập số lượng hợp lệ (> 0) cho thuốc "${medName}"!` };
      }
      lines.push(`${medName} x ${qty}`);
    }
    if (extraNoteInputEl && extraNoteInputEl.value.trim()) {
      lines.push(extraNoteInputEl.value.trim());
    }
    return { text: lines.length ? lines.join("\n") : emptyFallback };
  }

  function refreshAllDrugSelects() {
    document.querySelectorAll(".drug-row-select").forEach((sel) => {
      const prev = sel.value;
      if (prev === "__custom__") {
        sel.innerHTML = buildMedicineOptionsHtml("");
        sel.value = "__custom__";
      } else {
        sel.innerHTML = buildMedicineOptionsHtml(prev);
      }
    });
  }

  // -------------------- Patient Old Record Search & Auto-Fill (Create & Edit) --------------------
  function attachPatientSearch({ nameId, phoneId, yobId, addressId, btnId, dropdownId }) {
    const nameEl = document.getElementById(nameId);
    const phoneEl = document.getElementById(phoneId);
    const yobEl = document.getElementById(yobId);
    const addrEl = document.getElementById(addressId);
    const btnSearch = document.getElementById(btnId);
    const dropdown = document.getElementById(dropdownId);
    if (!nameEl || !btnSearch || !dropdown) return;

    let currentMatches = [];

    async function doSearch() {
      const q = (nameEl.value.trim() || phoneEl.value.trim());
      if (!q) {
        dropdown.classList.add("hidden");
        return;
      }
      try {
        currentMatches = await invokeBackend("search_patients", { query: q });
        if (!currentMatches || !currentMatches.length) {
          dropdown.innerHTML = `<div class="dropdown-item muted">Không tìm thấy bệnh nhân cũ</div>`;
          dropdown.classList.remove("hidden");
          return;
        }
        dropdown.innerHTML = currentMatches
          .map((p, idx) => {
            const vc = p.visit_count || 0;
            const lastInfo = vc > 0
              ? ` • Đã khám ${vc} lần (${formatDisplayDate(p.last_visit_date)}): ${escapeHtml((p.last_symptoms || "").slice(0, 48))}`
              : "";
            return `<div class="dropdown-item" data-idx="${idx}">
                <strong>${escapeHtml(p.full_name)}</strong> — ${escapeHtml(p.phone)}
                <small>Năm sinh: ${escapeHtml(p.birth_year || "")} • Địa chỉ: ${escapeHtml(p.address || "Không")}${lastInfo}</small>
              </div>`;
          })
          .join("");
        dropdown.classList.remove("hidden");
      } catch (err) {
        showToast(err.message, "error");
      }
    }

    btnSearch.addEventListener("click", doSearch);
    nameEl.addEventListener("input", debounce(() => {
      if (nameEl.value.trim().length >= 2) doSearch();
      else dropdown.classList.add("hidden");
    }, 180));

    dropdown.addEventListener("mousedown", (e) => {
      const item = e.target.closest(".dropdown-item");
      if (!item || item.dataset.idx == null) return;
      e.preventDefault();
      const p = currentMatches[Number(item.dataset.idx)];
      if (!p) return;
      nameEl.value = p.full_name || "";
      phoneEl.value = p.phone || "";
      yobEl.value = p.birth_year || 2000;
      addrEl.value = p.address || "Không";
      dropdown.classList.add("hidden");
      if (nameId === "full_name") {
        applyReturningPatientTkSuggestions(p);
      } else {
        showToast("Đã điền thông tin bệnh nhân cũ: " + p.full_name, "success");
      }
    });

    document.addEventListener("click", (e) => {
      if (e.target !== nameEl && e.target !== btnSearch && !dropdown.contains(e.target)) {
        dropdown.classList.add("hidden");
      }
    });
  }

  // -------------------- Smart Symptom Keyword Builder & Returning Patient (TK) --------------------
  const SYMPTOM_METHODS = [
    "thay băng",
    "lấy thuốc",
    "mổ",
    "cắt chỉ",
    "FNA",
    "lấy KQ FNA",
    "gởi GPB",
    "lấy KQ GPB",
    "lấy KQ HMMD",
    "hút dịch",
    "sau mổ",
    "siêu âm",
    "tư vấn mổ BV",
  ];

  const SYMPTOM_ORGANS = [
    // Nhóm K (Ung thư)
    { label: "K vú", cat: "k" },
    { label: "K phổi", cat: "k" },
    { label: "K tuyến giáp", cat: "k" },
    { label: "K tử cung", cat: "k" },
    { label: "K trực tràng", cat: "k" },
    { label: "K đại tràng", cat: "k" },
    { label: "K buồng trứng", cat: "k" },
    { label: "K gan", cat: "k" },
    { label: "K dạ dày", cat: "k" },
    // Nhóm Tuyến giáp / Cổ / Hạch
    { label: "tuyến giáp", cat: "neck" },
    { label: "bướu cổ", cat: "neck" },
    { label: "cường giáp", cat: "neck" },
    { label: "suy giáp", cat: "neck" },
    { label: "hạch cổ", cat: "neck" },
    { label: "u hạch nách", cat: "neck" },
    { label: "u cổ", cat: "neck" },
    { label: "sau gáy", cat: "neck" },
    { label: "tuyến mang tai", cat: "neck" },
    // Nhóm U / Bộ phận thường gặp
    { label: "u vú", cat: "organ" },
    { label: "vú", cat: "organ" },
    { label: "u nách", cat: "organ" },
    { label: "u lưng", cat: "organ" },
    { label: "u tay", cat: "organ" },
    { label: "ngón tay", cat: "organ" },
    { label: "u chân", cat: "organ" },
    { label: "u mông", cat: "organ" },
    { label: "u mặt", cat: "organ" },
    { label: "u đầu", cat: "organ" },
    { label: "u môi bé", cat: "organ" },
    { label: "u đùi", cat: "organ" },
    { label: "ngực", cat: "organ" },
    { label: "lưỡi", cat: "organ" },
    { label: "rốn", cat: "organ" },
    { label: "nhọt", cat: "organ" },
  ];

  const symptomControllers = { create: null, edit: null };

  function getActiveSymptomMethods() {
    const dbMethods = (state.symptomKeywords || []).filter((k) => k.kind === "method").map((k) => k.label);
    return dbMethods.length ? dbMethods : SYMPTOM_METHODS;
  }

  function getActiveSymptomOrgans() {
    const dbOrgans = (state.symptomKeywords || [])
      .filter((k) => k.kind === "organ")
      .map((k) => ({ label: k.label, cat: k.category || "organ", is_auto: k.is_auto || 0 }));
    return dbOrgans.length ? dbOrgans : SYMPTOM_ORGANS;
  }

  function detectBodyPart(symNorm) {
    const parts = [
      ["moi be", "môi bé"], ["tuyen giap", "tuyến giáp"], ["hach nach", "hạch nách"],
      ["hach co", "hạch cổ"], ["sau gay", "sau gáy"], ["ngon tay", "ngón tay"],
      ["tuyen mang tai", "tuyến mang tai"], ["nach", "nách"], ["lung", "lưng"],
      ["co", "cổ"], ["chan", "chân"], ["tay", "tay"], ["mong", "mông"],
      ["vu", "vú"], ["dau", "đầu"], ["mat", "mặt"], ["bung", "bụng"],
      ["vai", "vai"], ["nguc", "ngực"], ["dui", "đùi"], ["luoi", "lưỡi"], ["ron", "rốn"]
    ];
    for (const [k, label] of parts) {
      if (new RegExp("(^|\\s|\\(|\\+)" + k + "($|\\s|\\)|,|\\+)").test(symNorm)) return label;
    }
    return "";
  }

  function extractOrgansFromSingleSymptom(rawSym) {
    let s = cleanSpaces(rawSym);
    if (!s || normalizeVi(s) === "khong") return [];

    // Strip leading TK / Tkhám / Khám prefixes repeatedly
    s = s.replace(/^(t\.?k\.?|tái\s*khám|tkhám|khám)\s*[-:.,]*\s*/i, "");
    // Strip leading method words
    s = s.replace(/^(thay\s*băng|lấy\s*thuốc|sau\s*mổ|mổ|tiểu\s*phẫu|cắt\s*chỉ|rạch|hút\s*dịch|chọc\s*hút|lấy\s*kq(\s*(fna|gpb|hmmd))?|g[ởử]i\s*gpb|fna|siêu\s*âm|tư\s*vấn\s*mổ\s*bv)\s*[-:.,]*\s*/i, "");
    // Strip trailing method notes like "+ gởi GPB", "lấy thuốc", "xét nghiệm FNA", "đã mổ"
    s = s.replace(/\s*\+?\s*(g[ởử]i\s*gpb|lấy\s*kq(\s*(fna|gpb|hmmd))?|lấy\s*thuốc|xét\s*nghiệm\s*fna|fna|hút\s*dịch)\s*$/i, "");
    // Strip nested "- TK (...)" artifacts
    s = s.replace(/\b(tk|t\.?k\.?|tkhám)\b/gi, " ");
    s = s.replace(/[()]/g, " ");

    const rawParts = s.split(/[+,;]+/).map((x) => cleanSpaces(x.replace(/^[-:.,\s]+|[-:.,\s]+$/g, "")));
    const ignoreMethods = new Set([
      "", "khong", "k", "tk", "kham", "tkham", "thay bang", "lay thuoc", "mo", "sau mo",
      "cat chi", "fna", "lay kq", "lay kq fna", "lay kq gpb", "lay kq hmmd", "goi gpb", "gui gpb",
      "hut dich", "sieu am", "va hmmd", "xem kq fna", "zalo"
    ]);
    const results = [];
    for (const part of rawParts) {
      const cleaned = part.replace(/^(thay\s*băng|lấy\s*thuốc|mổ|cắt\s*chỉ)\s+/i, "").trim();
      const norm = normalizeVi(cleaned);
      if (cleaned.length >= 2 && !ignoreMethods.has(norm)) {
        results.push(cleaned);
      }
    }
    return results;
  }

  function extractRecentOrgansForPatient(p) {
    const srcList = Array.isArray(p.recent_symptoms) && p.recent_symptoms.length
      ? p.recent_symptoms
      : (p.last_symptoms ? [p.last_symptoms] : []);
    const seen = new Set();
    const organs = [];
    for (const sym of srcList) {
      for (const org of extractOrgansFromSingleSymptom(sym)) {
        const key = normalizeVi(org);
        if (!seen.has(key)) {
          seen.add(key);
          organs.push(org);
          if (organs.length >= 5) return organs;
        }
      }
    }
    return organs;
  }

  function capitalizeMethod(method) {
    if (!method) return "";
    if (/^[A-Z]/.test(method)) return method; // e.g., "FNA"
    return method.charAt(0).toUpperCase() + method.slice(1);
  }

  function composeSymptomString(mode, method, organ) {
    const m = cleanSpaces(method || "");
    const o = cleanSpaces(organ || "");
    if (mode === "TK") {
      return ["TK", m, o].filter(Boolean).join(" ") || "TK";
    }
    // Mode === "Khám"
    if (m) {
      const capM = capitalizeMethod(m);
      return o ? `${capM} ${o}` : capM;
    }
    return o ? `Khám ${o}` : "Khám";
  }

  function createSymptomBuilderController(panelEl, textareaEl, opts = {}) {
    if (!panelEl || !textareaEl) return null;
    const ctrlState = {
      mode: "Khám",
      method: "",
      organ: "",
      appendMode: false,
      filter: "",
    };

    const uid = opts.idPrefix || "sym";
    const manageShortcutHtml = opts.isCreateForm
      ? `<button type="button" id="${uid}ManageKwBtn" class="btn-link">Sửa / Thêm từ khóa</button>`
      : "";
    panelEl.innerHTML = `
      <div class="sym-section-head">
        <span class="sym-section-title">Loại khám &amp; Phương pháp</span>
        <div class="sym-tools">
          <label class="inline-check" title="Bật để nối thêm từ khóa vào cuối ô Khám bệnh bằng dấu +">
            <input type="checkbox" id="${uid}AppendChk" /> Nối thêm (+)
          </label>
          ${manageShortcutHtml}
        </div>
      </div>
      <div class="sym-chips" id="${uid}MethodsWrap"></div>
      <hr class="sym-divider" />
      <div class="sym-section-head">
        <span class="sym-section-title">Cơ quan / Loại bệnh thường gặp</span>
        <div class="sym-tools">
          <input type="text" id="${uid}OrganFilter" class="sym-filter-input" placeholder="Lọc cơ quan (phoi, nach, moi...)" />
        </div>
      </div>
      <div class="sym-chips sym-organ-chips" id="${uid}OrgansWrap"></div>
    `;

    const appendChk = panelEl.querySelector(`#${uid}AppendChk`);
    const methodsWrap = panelEl.querySelector(`#${uid}MethodsWrap`);
    const organsWrap = panelEl.querySelector(`#${uid}OrgansWrap`);
    const filterInput = panelEl.querySelector(`#${uid}OrganFilter`);
    const manageBtn = panelEl.querySelector(`#${uid}ManageKwBtn`);
    if (manageBtn) {
      manageBtn.addEventListener("click", () => {
        const tabBtn = document.querySelector('.tab-btn[data-tab="tab-settings"]');
        if (tabBtn) tabBtn.click();
        setTimeout(() => {
          const card = document.getElementById("symptomKeywordManagerCard");
          if (card) card.scrollIntoView({ behavior: "smooth", block: "start" });
        }, 80);
      });
    }

    function renderMethods() {
      const methods = getActiveSymptomMethods();
      methodsWrap.innerHTML =
        `<button type="button" class="sym-chip sym-chip-mode ${ctrlState.mode === "Khám" ? "active" : ""}" data-mode="Khám">Khám (BN mới)</button>` +
        `<button type="button" class="sym-chip sym-chip-mode ${ctrlState.mode === "TK" ? "active" : ""}" data-mode="TK">TK (Tái khám)</button>` +
        methods
          .map((m) => {
            const isAct = normalizeVi(m) === normalizeVi(ctrlState.method);
            return `<button type="button" class="sym-chip sym-chip-method ${isAct ? "active" : ""}" data-method="${escapeHtml(m)}">${escapeHtml(m)}</button>`;
          })
          .join("");
    }

    function renderOrgans() {
      const q = normalizeVi(ctrlState.filter);
      const allOrgans = getActiveSymptomOrgans();
      const filtered = q
        ? allOrgans.filter((item) => normalizeVi(item.label).includes(q))
        : allOrgans;
      if (!filtered.length) {
        organsWrap.innerHTML = `<span class="muted small-text">Không có từ khóa khớp "${escapeHtml(ctrlState.filter)}" — bạn có thể gõ trực tiếp ở ô trên.</span>`;
        return;
      }
      const activeOrganNorm = normalizeVi(ctrlState.organ);
      organsWrap.innerHTML = filtered
        .map((item) => {
          const isAct = activeOrganNorm && normalizeVi(item.label) === activeOrganNorm;
          const autoTip = item.is_auto ? ' title="Tự động học từ sổ khám thực tế"' : "";
          return `<button type="button" class="sym-chip sym-chip-${item.cat} ${isAct ? "active" : ""}" data-organ="${escapeHtml(item.label)}"${autoTip}>${escapeHtml(item.label)}</button>`;
        })
        .join("");
    }

    function syncButtonHighlights() {
      methodsWrap.querySelectorAll(".sym-chip-mode").forEach((b) => {
        b.classList.toggle("active", b.dataset.mode === ctrlState.mode);
      });
      methodsWrap.querySelectorAll(".sym-chip-method").forEach((b) => {
        b.classList.toggle("active", normalizeVi(b.dataset.method) === normalizeVi(ctrlState.method));
      });
      const activeOrganNorm = normalizeVi(ctrlState.organ);
      organsWrap.querySelectorAll(".sym-chip[data-organ]").forEach((b) => {
        b.classList.toggle("active", activeOrganNorm && normalizeVi(b.dataset.organ) === activeOrganNorm);
      });
      // Also sync active state on returning-patient organ chips if present
      if (opts.isCreateForm) {
        document.querySelectorAll("#tkChipsWrap .tk-chip-organ").forEach((b) => {
          b.classList.toggle("active", activeOrganNorm && normalizeVi(b.dataset.organ) === activeOrganNorm);
        });
      }
    }

    function writeToTextarea(text) {
      textareaEl.value = text;
      if (opts.isCreateForm) state.examineAutoFilled = true;
      textareaEl.focus();
    }

    function applyComposed() {
      syncButtonHighlights();
      writeToTextarea(composeSymptomString(ctrlState.mode, ctrlState.method, ctrlState.organ));
    }

    function appendPiece(piece) {
      const cur = textareaEl.value.trim();
      if (!cur || normalizeVi(cur) === "khong") {
        writeToTextarea(piece);
      } else {
        writeToTextarea(`${cur} + ${piece}`);
      }
    }

    appendChk.addEventListener("change", () => {
      ctrlState.appendMode = appendChk.checked;
    });

    filterInput.addEventListener("input", () => {
      ctrlState.filter = filterInput.value;
      renderOrgans();
    });

    methodsWrap.addEventListener("click", (e) => {
      const modeBtn = e.target.closest(".sym-chip-mode");
      if (modeBtn) {
        ctrlState.mode = modeBtn.dataset.mode;
        applyComposed();
        return;
      }
      const methodBtn = e.target.closest(".sym-chip-method");
      if (methodBtn) {
        const m = methodBtn.dataset.method;
        if (ctrlState.appendMode) {
          appendPiece(m);
          return;
        }
        // Toggle off if clicking the already-active method
        ctrlState.method = normalizeVi(ctrlState.method) === normalizeVi(m) ? "" : m;
        applyComposed();
      }
    });

    organsWrap.addEventListener("click", (e) => {
      const orgBtn = e.target.closest(".sym-chip[data-organ]");
      if (!orgBtn) return;
      const org = orgBtn.dataset.organ;
      if (ctrlState.appendMode) {
        appendPiece(org);
        return;
      }
      // Toggle off if clicking the already-active organ
      ctrlState.organ = normalizeVi(ctrlState.organ) === normalizeVi(org) ? "" : org;
      applyComposed();
    });

    renderMethods();
    renderOrgans();
    syncButtonHighlights();

    return {
      refreshKeywords() {
        renderMethods();
        renderOrgans();
        syncButtonHighlights();
      },
      setState(next = {}, shouldWrite = false) {
        if (typeof next.mode === "string") ctrlState.mode = next.mode;
        if (typeof next.method === "string") ctrlState.method = next.method;
        if (typeof next.organ === "string") ctrlState.organ = next.organ;
        syncButtonHighlights();
        if (shouldWrite) writeToTextarea(composeSymptomString(ctrlState.mode, ctrlState.method, ctrlState.organ));
      },
      selectOrgan(org) {
        if (ctrlState.appendMode) {
          appendPiece(org);
          return;
        }
        ctrlState.organ = org;
        applyComposed();
      },
      syncFromText(rawText) {
        const raw = cleanSpaces(rawText || "");
        const norm = normalizeVi(raw);
        ctrlState.mode = /^(tk|tai kham|tkham)\b/.test(norm) ? "TK" : "Khám";
        ctrlState.method = "";
        for (const m of getActiveSymptomMethods()) {
          if (norm.includes(normalizeVi(m))) {
            ctrlState.method = m;
            break;
          }
        }
        const extracted = extractOrgansFromSingleSymptom(raw);
        ctrlState.organ = extracted[0] || "";
        syncButtonHighlights();
      },
      resetToNewPatient() {
        ctrlState.mode = "Khám";
        ctrlState.method = "";
        ctrlState.organ = "";
        ctrlState.appendMode = false;
        ctrlState.filter = "";
        appendChk.checked = false;
        filterInput.value = "";
        renderOrgans();
        syncButtonHighlights();
      },
    };
  }

  function buildPrimaryTkSymptom(lastSym) {
    const raw = cleanSpaces(lastSym);
    const norm = normalizeVi(raw);
    if (!raw || norm === "khong" || norm === "k") {
      return { primary: "TK", method: "", organ: "", thayBang: "TK thay băng" };
    }
    const extractedOrgans = extractOrgansFromSingleSymptom(raw);
    const primaryOrgan = extractedOrgans[0] || detectBodyPart(norm);
    const thayBang = primaryOrgan ? `TK thay băng ${primaryOrgan}` : "TK thay băng";

    // If previous visit involved surgery/mổ/tiểu phẫu/rạch -> prioritize TK thay băng!
    if (/\b(mo|tieu phau|rach|cat chi)\b/.test(norm) && !/\bda mo\b/.test(norm)) {
      return { primary: thayBang, method: "thay băng", organ: primaryOrgan, thayBang };
    }
    // Check if previous visit had an explicit method like lấy KQ FNA / lấy thuốc / thay băng
    let detectedMethod = "";
    for (const m of getActiveSymptomMethods()) {
      if (norm.includes(normalizeVi(m)) && !/\bda mo\b/.test(norm)) {
        detectedMethod = m;
        break;
      }
    }
    // If previous visit already started with TK / Tái khám / Tkhám -> keep clean TK symptom
    if (/^(tk|tai kham|tkham)\b/i.test(norm)) {
      const cleaned = raw.replace(/^(tk|t\.?k\.?|tái\s*khám|tkhám)\s*[-:]?\s*/i, "").trim();
      return { primary: cleaned ? `TK ${cleaned}` : "TK", method: detectedMethod, organ: primaryOrgan, thayBang };
    }
    // If previous visit started with Khám -> convert Khám ... to TK ...
    if (/^kham\b/i.test(norm)) {
      const cleaned = raw.replace(/^khám\s*[-:]?\s*/i, "").trim();
      return { primary: cleaned ? `TK ${cleaned}` : "TK", method: detectedMethod, organ: primaryOrgan, thayBang };
    }
    return { primary: `TK ${raw}`, method: detectedMethod, organ: primaryOrgan, thayBang };
  }

  function applyReturningPatientTkSuggestions(p) {
    const examEl = document.getElementById("examine");
    const stripEl = document.getElementById("tkQuickStrip");
    const infoEl = document.getElementById("tkStripInfo");
    const chipsEl = document.getElementById("tkChipsWrap");
    if (!examEl || !stripEl) return;

    const lastSym = cleanSpaces(p.last_symptoms || "");
    const lastDrugs = (p.last_drugs_text || "").trim();
    const { primary, method, organ } = buildPrimaryTkSymptom(lastSym);
    const recentOrgans = extractRecentOrgansForPatient(p);
    const activeOrgan = organ || recentOrgans[0] || "";

    // Sync the standard Symptom Keyword Builder below into TK mode with this patient's latest organ pre-selected!
    if (symptomControllers.create) {
      symptomControllers.create.setState({ mode: "TK", method, organ: activeOrgan }, false);
    }

    // Auto-fill #examine with #1 prioritized TK suggestion (only if field is default/empty/previously auto-filled)
    const curVal = examEl.value.trim();
    if (!curVal || curVal === "Không" || state.examineAutoFilled) {
      examEl.value = primary;
      state.examineAutoFilled = true;
    }

    const vc = p.visit_count || 1;
    const lastDateStr = p.last_visit_date ? formatDisplayDate(p.last_visit_date) : "";
    infoEl.textContent = `Bệnh nhân cũ (đã khám ${vc} lần${lastDateStr ? ", gần nhất " + lastDateStr : ""}) • Gần nhất: "${lastSym || "Không"}" — Ưu tiên TK & cơ quan gần nhất:`;

    let html = `<button type="button" class="tk-chip tk-chip-primary" data-sym="${escapeHtml(primary)}">${escapeHtml(primary)} (Ưu tiên)</button>`;

    if (recentOrgans.length) {
      html += recentOrgans
        .map((org, idx) => {
          const isAct = normalizeVi(org) === normalizeVi(activeOrgan);
          const lbl = idx === 0 ? `${org} (gần nhất)` : org;
          return `<button type="button" class="tk-chip tk-chip-organ ${isAct ? "active" : ""}" data-organ="${escapeHtml(org)}" title="Bấm để ghép cơ quan này với phương pháp bên dưới">${escapeHtml(lbl)}</button>`;
        })
        .join("");
    }

    if (lastDrugs && normalizeVi(lastDrugs) !== "khong") {
      html += `<button type="button" class="tk-chip tk-chip-drug" id="btnReuseLastDrugs" title="${escapeHtml(lastDrugs)}">Dùng lại đơn thuốc lần trước</button>`;
    }

    chipsEl.innerHTML = html;
    stripEl.classList.remove("hidden");

    chipsEl.querySelectorAll(".tk-chip[data-sym]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const val = btn.getAttribute("data-sym");
        examEl.value = val;
        state.examineAutoFilled = true;
        if (symptomControllers.create) symptomControllers.create.syncFromText(val);
        examEl.focus();
      });
    });

    chipsEl.querySelectorAll(".tk-chip-organ[data-organ]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const org = btn.getAttribute("data-organ");
        if (symptomControllers.create) {
          symptomControllers.create.selectOrgan(org);
        } else {
          examEl.value = `TK ${org}`;
          examEl.focus();
        }
      });
    });

    const reuseBtn = document.getElementById("btnReuseLastDrugs");
    if (reuseBtn) {
      reuseBtn.addEventListener("click", () => {
        setDrugRowsFromText(document.getElementById("createDrugRows"), lastDrugs, null, null);
        showToast("Đã nạp lại đơn thuốc từ lần khám gần nhất!", "success");
      });
    }

    showToast(`BN cũ (${vc} lần) — đã tự gợi ý "${primary}"`, "success");
  }

  // -------------------- Drug Combos (1-Click Pills & Combo Manager) --------------------
  function applyComboToRows(containerEl, items, appendMode) {
    if (!items || !items.length) return;
    if (!appendMode) {
      containerEl.innerHTML = "";
    } else {
      // Remove any trailing blank rows before appending
      containerEl.querySelectorAll(".drug-row").forEach((row) => {
        const sel = row.querySelector(".drug-row-select");
        if (sel && !sel.value) row.remove();
      });
    }
    items.forEach((it) => {
      addDrugRow(containerEl, it.medicine_name, it.quantity);
    });
  }

  function renderComboBarInto(barEl, targetRowsEl, getAppendMode) {
    if (!barEl) return;
    if (!state.combos.length) {
      barEl.innerHTML = `<span class="muted small-text">Chưa có combo nào (vào Tab 4 để tạo combo thuốc hay dùng)</span>`;
      return;
    }
    barEl.innerHTML = state.combos
      .map((c) => {
        const tip = (c.items || []).map((it) => `${it.medicine_name} x ${it.quantity}`).join(" + ");
        return `<button type="button" class="combo-pill" data-combo-id="${c.id}" title="${escapeHtml(tip)}">${escapeHtml(c.name)}</button>`;
      })
      .join("");

    barEl.querySelectorAll(".combo-pill").forEach((btn) => {
      btn.addEventListener("click", () => {
        const cid = Number(btn.dataset.comboId);
        const combo = state.combos.find((x) => x.id === cid);
        if (!combo) return;
        const append = typeof getAppendMode === "function" ? getAppendMode() : false;
        applyComboToRows(targetRowsEl, combo.items, append);
        showToast(`Đã áp dụng combo: ${combo.name}`, "success");
      });
    });
  }

  function renderAllComboBars() {
    renderComboBarInto(
      document.getElementById("createComboBar"),
      document.getElementById("createDrugRows"),
      () => Boolean(document.getElementById("chkAppendCombo") && document.getElementById("chkAppendCombo").checked)
    );
    renderComboBarInto(
      document.getElementById("editComboBar"),
      document.getElementById("editDrugRows"),
      () => false
    );
  }

  function renderCombosTable() {
    const tbody = document.getElementById("combosTbody");
    if (!tbody) return;
    if (!state.combos.length) {
      tbody.innerHTML = `<tr><td colspan="4" class="empty-cell">Chưa có combo thuốc nào</td></tr>`;
      return;
    }
    tbody.innerHTML = state.combos
      .map((c, idx) => {
        const detail = (c.items || []).map((it) => `${it.medicine_name} x ${it.quantity}`).join("\n");
        return `<tr>
          <td class="col-stt">${c.sort_order || idx + 1}</td>
          <td><strong>${escapeHtml(c.name)}</strong></td>
          <td class="pre-wrap small-text">${escapeHtml(detail)}</td>
          <td class="col-act">
            <div class="row-actions">
              <button type="button" class="btn btn-secondary btn-sm btn-edit-combo" data-id="${c.id}">Sửa</button>
              <button type="button" class="btn btn-danger btn-sm btn-del-combo" data-id="${c.id}">Xóa</button>
            </div>
          </td>
        </tr>`;
      })
      .join("");
  }

  function initComboManager() {
    const editorRows = document.getElementById("comboEditorRows");
    if (!editorRows) return;

    const resetComboForm = () => {
      document.getElementById("comboEditId").value = "0";
      document.getElementById("comboNameInput").value = "";
      document.getElementById("comboSortInput").value = String(state.combos.length + 1);
      document.getElementById("comboFormHeading").textContent = "Thêm Combo thuốc mới";
      resetDrugRows(editorRows);
    };

    const shortcutBtn = document.getElementById("btnManageCombosShortcut");
    if (shortcutBtn) {
      shortcutBtn.addEventListener("click", () => {
        switchToTab("tab-settings");
        const card = document.getElementById("comboManagerCard");
        if (card) card.scrollIntoView({ behavior: "smooth" });
      });
    }

    document.getElementById("btnAddComboEditorRow").addEventListener("click", () => {
      const row = addDrugRow(editorRows);
      row.querySelector(".drug-row-select").focus();
    });
    document.getElementById("btnResetComboEditor").addEventListener("click", resetComboForm);

    document.getElementById("btnSaveCombo").addEventListener("click", async () => {
      const id = Number(document.getElementById("comboEditId").value) || 0;
      const name = document.getElementById("comboNameInput").value.trim();
      const sortOrder = parseInt(document.getElementById("comboSortInput").value, 10) || 50;
      const ser = serializeDrugRows(editorRows, null, "");
      if (ser.error) return showToast(ser.error, "error");
      if (!name) return showToast("Vui lòng nhập tên hiển thị cho Combo!", "error");

      const parsed = parseDrugsTextToItems(ser.text);
      const items = parsed.items.map((x) => ({ medicine_name: x.name, quantity: x.quantity }));
      if (!items.length) return showToast("Vui lòng chọn ít nhất 1 loại thuốc và số lượng!", "error");

      try {
        await invokeBackend("save_drug_combo", { id, name, items, sort_order: sortOrder });
        await loadCombos();
        renderCombosTable();
        resetComboForm();
        showToast(id > 0 ? "Đã cập nhật Combo thuốc!" : "Đã thêm Combo thuốc mới!", "success");
      } catch (err) {
        showToast("Lỗi lưu Combo: " + err.message, "error");
      }
    });

    document.getElementById("combosTbody").addEventListener("click", async (e) => {
      const editBtn = e.target.closest(".btn-edit-combo");
      if (editBtn) {
        const cid = Number(editBtn.dataset.id);
        const combo = state.combos.find((x) => x.id === cid);
        if (!combo) return;
        document.getElementById("comboEditId").value = String(combo.id);
        document.getElementById("comboNameInput").value = combo.name;
        document.getElementById("comboSortInput").value = String(combo.sort_order || 50);
        document.getElementById("comboFormHeading").textContent = `Đang sửa Combo: ${combo.name}`;
        applyComboToRows(editorRows, combo.items, false);
        document.getElementById("comboNameInput").focus();
        return;
      }
      const delBtn = e.target.closest(".btn-del-combo");
      if (delBtn) {
        const cid = Number(delBtn.dataset.id);
        if (!confirm("Xóa Combo thuốc này?")) return;
        try {
          await invokeBackend("delete_drug_combo", { id: cid });
          await loadCombos();
          renderCombosTable();
          showToast("Đã xóa Combo thuốc!", "success");
        } catch (err) {
          showToast(err.message, "error");
        }
      }
    });

    document.getElementById("btnMineCombos").addEventListener("click", async () => {
      const panel = document.getElementById("minedCombosPanel");
      const listEl = document.getElementById("minedCombosList");
      try {
        const mined = await invokeBackend("mine_top_combos", { limit: 20 });
        panel.classList.remove("hidden");
        if (!mined || !mined.length) {
          listEl.innerHTML = `<p class="muted">Chưa có đủ dữ liệu đơn thuốc để thống kê.</p>`;
          return;
        }
        listEl.innerHTML = mined
          .map(
            (m, i) => `<div class="mini-row" style="align-items:center;">
              <div><strong>#${i + 1} (${m.count} lần — ${m.percentage}%)</strong>: ${escapeHtml(m.label)}</div>
              <button type="button" class="btn btn-outline btn-sm btn-use-mined" data-idx="${i}">+ Nạp vào ô tạo Combo</button>
            </div>`
          )
          .join("");
        listEl.querySelectorAll(".btn-use-mined").forEach((btn) => {
          btn.addEventListener("click", () => {
            const m = mined[Number(btn.dataset.idx)];
            if (!m) return;
            document.getElementById("comboEditId").value = "0";
            document.getElementById("comboNameInput").value = m.label.slice(0, 48);
            document.getElementById("comboSortInput").value = String(state.combos.length + 1);
            document.getElementById("comboFormHeading").textContent = "Tạo Combo từ thống kê thực tế";
            applyComboToRows(editorRows, m.items, false);
            document.getElementById("comboNameInput").focus();
          });
        });
      } catch (err) {
        showToast(err.message, "error");
      }
    });
  }

  function initPatientSearch() {
    attachPatientSearch({
      nameId: "full_name",
      phoneId: "phone",
      yobId: "yearOfBirth",
      addressId: "address",
      btnId: "btnSearchPatient",
      dropdownId: "patientDropdown",
    });
    attachPatientSearch({
      nameId: "editFullName",
      phoneId: "editPhone",
      yobId: "editYearOfBirth",
      addressId: "editAddress",
      btnId: "btnEditSearchPatient",
      dropdownId: "editPatientDropdown",
    });
  }

  // -------------------- Submit New Visit (Double-Submit Protected) --------------------
  function initPatientForm() {
    const form = document.getElementById("patientForm");
    const dateEl = document.getElementById("examineDay");
    const savedDate = localStorage.getItem("lastExamineDay");
    dateEl.value = savedDate || todayISO();

    dateEl.addEventListener("change", () => {
      if (dateEl.value) localStorage.setItem("lastExamineDay", dateEl.value);
    });

    const createDrugRowsEl = document.getElementById("createDrugRows");
    document.getElementById("btnAddCreateDrugRow").addEventListener("click", () => {
      const row = addDrugRow(createDrugRowsEl);
      row.querySelector(".drug-row-select").focus();
    });
    document.getElementById("btnClearCreateDrugRows").addEventListener("click", () => {
      resetDrugRows(createDrugRowsEl);
    });

    function resetFieldsKeepDate() {
      const keepDate = dateEl.value || todayISO();
      form.reset();
      dateEl.value = keepDate;
      document.getElementById("yearOfBirth").value = "2000";
      document.getElementById("address").value = "Không";
      document.getElementById("examine").value = "Không";
      state.examineAutoFilled = false;
      const stripEl = document.getElementById("tkQuickStrip");
      if (stripEl) stripEl.classList.add("hidden");
      if (symptomControllers.create) symptomControllers.create.resetToNewPatient();
      resetDrugRows(createDrugRowsEl);
      document.getElementById("protocol").value = "Không";
    }

    document.getElementById("examine").addEventListener("input", () => {
      state.examineAutoFilled = false;
    });

    document.getElementById("btnResetForm").addEventListener("click", resetFieldsKeepDate);

    form.addEventListener("submit", async (e) => {
      e.preventDefault();
      if (state.isSubmitting) return;

      const drugSer = serializeDrugRows(createDrugRowsEl, null, "Không");
      if (drugSer.error) {
        showToast(drugSer.error, "error");
        return;
      }

      const payload = {
        visit_date: dateEl.value || todayISO(),
        phone: document.getElementById("phone").value.trim(),
        full_name: document.getElementById("full_name").value.trim(),
        birth_year: parseInt(document.getElementById("yearOfBirth").value, 10) || 2000,
        address: document.getElementById("address").value.trim() || "Không",
        symptoms: document.getElementById("examine").value.trim() || "Không",
        drugs_text: drugSer.text,
        protocol: document.getElementById("protocol").value.trim() || "Không",
      };

      if (!payload.phone || !payload.full_name) {
        showToast("Vui lòng nhập đủ Số điện thoại và Họ và tên!", "error");
        return;
      }

      const submitBtn = document.getElementById("btnSubmitForm");
      state.isSubmitting = true;
      submitBtn.disabled = true;
      submitBtn.textContent = "Đang lưu...";

      try {
        await invokeBackend("create_visit", { input: payload });
        localStorage.setItem("lastExamineDay", payload.visit_date);
        resetFieldsKeepDate();
        state.page = 1;
        await loadVisits();
        await loadMedicines(); // in case a new custom medicine was auto-registered
        const prevKwCount = (state.symptomKeywords || []).length;
        await loadSymptomKeywords();
        if (state.symptomKeywords.length > prevKwCount) {
          showToast("Đã lưu & tự động học thêm từ khóa bệnh mới vào khung chọn nhanh!", "success");
        } else {
          showToast("Đã lưu thông tin khám bệnh thành công!", "success");
        }
      } catch (err) {
        showToast("Lỗi lưu dữ liệu: " + err.message, "error");
      } finally {
        state.isSubmitting = false;
        submitBtn.disabled = false;
        submitBtn.textContent = "Gửi đi";
      }
    });
  }

  // -------------------- Paginated Visits Table --------------------
  async function loadVisits() {
    const query = document.getElementById("tableSearch").value.trim();
    const fromDate = document.getElementById("filterFromDate").value;
    const toDate = document.getElementById("filterToDate").value;

    try {
      const res = await invokeBackend("list_visits", {
        query,
        from_date: fromDate,
        to_date: toDate,
        page: state.page,
        page_size: state.pageSize,
      });
      state.visits = res.items || [];
      state.totalVisits = res.total || 0;
      renderVisitsTable(query);
    } catch (err) {
      showToast("Không thể tải danh sách: " + err.message, "error");
    }
  }

  function renderVisitsTable(searchTerm) {
    const tbody = document.getElementById("visitsTbody");
    const totalPages = Math.max(1, Math.ceil(state.totalVisits / state.pageSize));
    if (state.page > totalPages) state.page = totalPages;

    document.getElementById("tableSummary").textContent =
      `Tổng: ${state.totalVisits.toLocaleString("vi-VN")} lượt khám (hiển thị ${state.visits.length} dòng/trang)`;
    document.getElementById("pageIndicator").textContent = `Trang ${state.page} / ${totalPages}`;
    document.getElementById("btnPrevPage").disabled = state.page <= 1;
    document.getElementById("btnNextPage").disabled = state.page >= totalPages;

    if (!state.visits.length) {
      tbody.innerHTML = `<tr><td colspan="10" class="empty-cell">Không tìm thấy dữ liệu!</td></tr>`;
      return;
    }

    const startStt = (state.page - 1) * state.pageSize;
    tbody.innerHTML = state.visits
      .map((v, idx) => {
        const stt = startStt + idx + 1;
        return `<tr data-id="${v.id}">
          <td class="col-stt">${stt}</td>
          <td class="col-date">${escapeHtml(formatDisplayDate(v.visit_date))}</td>
          <td class="col-phone">${highlightText(v.phone, searchTerm)}</td>
          <td class="col-name">${highlightText(v.full_name, searchTerm)}</td>
          <td class="col-yob">${escapeHtml(v.birth_year || "")}</td>
          <td class="col-addr">${highlightText(v.address, searchTerm)}</td>
          <td class="col-exam pre-wrap">${highlightText(v.symptoms, searchTerm)}</td>
          <td class="col-drug pre-wrap">${highlightText(v.drugs_text, searchTerm)}</td>
          <td class="col-proto pre-wrap">${highlightText(v.protocol, searchTerm)}</td>
          <td class="col-act">
            <div class="row-actions">
              <button type="button" class="btn btn-secondary btn-sm btn-edit" data-id="${v.id}">Sửa</button>
              <button type="button" class="btn btn-danger btn-sm btn-del" data-id="${v.id}">Xóa</button>
            </div>
          </td>
        </tr>`;
      })
      .join("");
  }

  function initTableControls() {
    const searchEl = document.getElementById("tableSearch");
    const fromEl = document.getElementById("filterFromDate");
    const toEl = document.getElementById("filterToDate");
    const pageSizeEl = document.getElementById("pageSizeSelect");

    searchEl.addEventListener(
      "input",
      debounce(() => {
        state.page = 1;
        loadVisits();
      }, 150)
    );

    fromEl.addEventListener("change", () => {
      state.page = 1;
      loadVisits();
    });
    toEl.addEventListener("change", () => {
      state.page = 1;
      loadVisits();
    });
    pageSizeEl.addEventListener("change", () => {
      state.pageSize = parseInt(pageSizeEl.value, 10) || 50;
      state.page = 1;
      loadVisits();
    });

    document.getElementById("btnClearFilter").addEventListener("click", () => {
      searchEl.value = "";
      fromEl.value = "";
      toEl.value = "";
      state.page = 1;
      loadVisits();
    });

    document.getElementById("btnPrevPage").addEventListener("click", () => {
      if (state.page > 1) {
        state.page--;
        loadVisits();
      }
    });

    document.getElementById("btnNextPage").addEventListener("click", () => {
      const totalPages = Math.max(1, Math.ceil(state.totalVisits / state.pageSize));
      if (state.page < totalPages) {
        state.page++;
        loadVisits();
      }
    });

    // Event delegation on tbody (zero memory leak!)
    document.getElementById("visitsTbody").addEventListener("click", async (e) => {
      const editBtn = e.target.closest(".btn-edit");
      if (editBtn) {
        const id = Number(editBtn.dataset.id);
        const visit = state.visits.find((x) => x.id === id);
        if (visit) openEditModal(visit);
        return;
      }
      const delBtn = e.target.closest(".btn-del");
      if (delBtn) {
        const id = Number(delBtn.dataset.id);
        if (!confirm("Bạn có chắc chắn muốn xóa dòng này không?")) return;
        try {
          await invokeBackend("delete_visit", { id });
          await loadVisits();
          showToast("Đã xóa bản ghi!", "success");
        } catch (err) {
          showToast("Lỗi xóa: " + err.message, "error");
        }
      }
    });

    document.getElementById("btnExportImage").addEventListener("click", exportCurrentTableToImage);
    document.getElementById("btnExportCSV").addEventListener("click", () => exportVisitsCSV(false));
  }

  // -------------------- Edit Modal --------------------
  function openEditModal(v) {
    document.getElementById("editVisitId").value = v.id;
    document.getElementById("editExamineDay").value = v.visit_date || todayISO();
    document.getElementById("editPhone").value = v.phone || "";
    document.getElementById("editFullName").value = v.full_name || "";
    document.getElementById("editYearOfBirth").value = v.birth_year || 2000;
    document.getElementById("editAddress").value = v.address || "Không";
    document.getElementById("editExamine").value = v.symptoms || "Không";
    document.getElementById("editProtocol").value = v.protocol || "Không";
    if (symptomControllers.edit) {
      symptomControllers.edit.syncFromText(v.symptoms || "");
    }
    setDrugRowsFromText(
      document.getElementById("editDrugRows"),
      v.drugs_text || "Không",
      document.getElementById("editExtraDrugNoteWrap"),
      document.getElementById("editExtraDrugNote")
    );
    document.getElementById("editPatientDropdown").classList.add("hidden");
    document.getElementById("editModal").classList.remove("hidden");
  }

  function closeEditModal() {
    document.getElementById("editModal").classList.add("hidden");
  }

  function initEditModal() {
    const editDrugRowsEl = document.getElementById("editDrugRows");
    document.getElementById("btnAddEditDrugRow").addEventListener("click", () => {
      const row = addDrugRow(editDrugRowsEl);
      row.querySelector(".drug-row-select").focus();
    });
    document.getElementById("btnClearEditDrugRows").addEventListener("click", () => {
      resetDrugRows(editDrugRowsEl);
      document.getElementById("editExtraDrugNote").value = "";
      document.getElementById("editExtraDrugNoteWrap").classList.add("hidden");
    });

    document.getElementById("btnCloseEditModal").addEventListener("click", closeEditModal);
    document.getElementById("btnCancelEdit").addEventListener("click", closeEditModal);
    document.getElementById("editModalBackdrop").addEventListener("click", closeEditModal);

    document.getElementById("editForm").addEventListener("submit", async (e) => {
      e.preventDefault();
      const drugSer = serializeDrugRows(editDrugRowsEl, document.getElementById("editExtraDrugNote"), "Không");
      if (drugSer.error) {
        showToast(drugSer.error, "error");
        return;
      }
      const saveBtn = document.getElementById("btnSaveEdit");
      saveBtn.disabled = true;
      try {
        const id = Number(document.getElementById("editVisitId").value);
        const input = {
          visit_date: document.getElementById("editExamineDay").value,
          phone: document.getElementById("editPhone").value.trim(),
          full_name: document.getElementById("editFullName").value.trim(),
          birth_year: parseInt(document.getElementById("editYearOfBirth").value, 10) || 2000,
          address: document.getElementById("editAddress").value.trim() || "Không",
          symptoms: document.getElementById("editExamine").value.trim() || "Không",
          drugs_text: drugSer.text,
          protocol: document.getElementById("editProtocol").value.trim() || "Không",
        };
        await invokeBackend("update_visit", { id, input });
        closeEditModal();
        await loadVisits();
        await loadMedicines();
        await loadSymptomKeywords();
        showToast("Đã cập nhật bản ghi thành công!", "success");
      } catch (err) {
        showToast("Lỗi cập nhật: " + err.message, "error");
      } finally {
        saveBtn.disabled = false;
      }
    });
  }

  // -------------------- Zero-CDN Canvas Table Image Export --------------------
  function exportCurrentTableToImage() {
    if (!state.visits.length) {
      showToast("Không có dữ liệu trên trang hiện tại để xuất ảnh!", "error");
      return;
    }
    const headers = ["STT", "Ngày khám", "SĐT", "Họ và tên", "NS", "Địa chỉ", "Khám bệnh", "Thuốc", "Phác đồ"];
    const colWidths = [46, 95, 108, 165, 58, 145, 200, 260, 130];
    const totalW = colWidths.reduce((a, b) => a + b, 0) + 20;
    const padX = 7;
    const padY = 6;
    const lineH = 18;

    const canvas = document.createElement("canvas");
    const ctx = canvas.getContext("2d");
    ctx.font = "13px Segoe UI, Arial, sans-serif";

    function wrapLines(text, maxW) {
      const rawLines = String(text || "").split("\n");
      const out = [];
      for (const rl of rawLines) {
        const words = rl.split(/\s+/);
        let cur = "";
        for (const w of words) {
          const test = cur ? cur + " " + w : w;
          if (ctx.measureText(test).width > maxW - padX * 2 && cur) {
            out.push(cur);
            cur = w;
          } else {
            cur = test;
          }
        }
        out.push(cur);
      }
      return out.length ? out : [""];
    }

    const startStt = (state.page - 1) * state.pageSize;
    const rows = state.visits.map((v, i) => [
      String(startStt + i + 1),
      formatDisplayDate(v.visit_date),
      v.phone || "",
      v.full_name || "",
      String(v.birth_year || ""),
      v.address || "",
      v.symptoms || "",
      v.drugs_text || "",
      v.protocol || "",
    ]);

    const rowLayouts = rows.map((r) => {
      const cellLines = r.map((cell, ci) => wrapLines(cell, colWidths[ci]));
      const maxLines = Math.max(...cellLines.map((l) => l.length));
      return { cellLines, height: Math.max(30, maxLines * lineH + padY * 2) };
    });

    const headerH = 38;
    const titleH = 44;
    const totalH = titleH + headerH + rowLayouts.reduce((s, r) => s + r.height, 0) + 16;

    canvas.width = totalW;
    canvas.height = totalH;

    ctx.fillStyle = "#ffffff";
    ctx.fillRect(0, 0, totalW, totalH);

    // Title
    ctx.fillStyle = "#0f172a";
    ctx.font = "bold 16px Segoe UI, Arial, sans-serif";
    ctx.fillText(`DANH SÁCH KHÁM BỆNH (Trang ${state.page} — ${state.visits.length} dòng)`, 10, 28);

    // Header row
    let y = titleH;
    let x = 10;
    ctx.fillStyle = "#e2e8f0";
    ctx.fillRect(10, y, totalW - 20, headerH);
    ctx.strokeStyle = "#94a3b8";
    ctx.lineWidth = 1;
    ctx.strokeRect(10, y, totalW - 20, headerH);

    ctx.fillStyle = "#0f172a";
    ctx.font = "bold 13px Segoe UI, Arial, sans-serif";
    for (let ci = 0; ci < headers.length; ci++) {
      ctx.fillText(headers[ci], x + padX, y + 24);
      x += colWidths[ci];
      if (ci < headers.length - 1) {
        ctx.beginPath();
        ctx.moveTo(x, y);
        ctx.lineTo(x, y + headerH);
        ctx.stroke();
      }
    }
    y += headerH;

    // Body rows
    ctx.font = "13px Segoe UI, Arial, sans-serif";
    rowLayouts.forEach((rl, rIdx) => {
      if (rIdx % 2 === 1) {
        ctx.fillStyle = "#f8fafc";
        ctx.fillRect(10, y, totalW - 20, rl.height);
      }
      ctx.strokeStyle = "#cbd5e1";
      ctx.strokeRect(10, y, totalW - 20, rl.height);
      x = 10;
      ctx.fillStyle = "#1f2937";
      rl.cellLines.forEach((lines, ci) => {
        lines.forEach((ln, li) => {
          ctx.fillText(ln, x + padX, y + padY + 13 + li * lineH);
        });
        x += colWidths[ci];
        if (ci < headers.length - 1) {
          ctx.beginPath();
          ctx.moveTo(x, y);
          ctx.lineTo(x, y + rl.height);
          ctx.stroke();
        }
      });
      y += rl.height;
    });

    const dataUrl = canvas.toDataURL("image/png");
    document.getElementById("exportedTableImg").src = dataUrl;
    document.getElementById("btnDownloadImage").href = dataUrl;
    document.getElementById("imageModal").classList.remove("hidden");
  }

  function initImageModal() {
    const close = () => document.getElementById("imageModal").classList.add("hidden");
    document.getElementById("btnCloseImageModal").addEventListener("click", close);
    document.getElementById("btnDoneImageModal").addEventListener("click", close);
    document.getElementById("imageModalBackdrop").addEventListener("click", close);
  }

  // -------------------- Tab 2: Drug Import, Export & Remainder --------------------
  async function loadRecentImports() {
    try {
      const items = await invokeBackend("list_recent_imports", { limit: 40 });
      const tbody = document.getElementById("recentImportsTbody");
      if (!items || !items.length) {
        tbody.innerHTML = `<tr><td colspan="4" class="empty-cell">Chưa có dữ liệu nhập thuốc</td></tr>`;
        return;
      }
      tbody.innerHTML = items
        .map(
          (it) => `<tr>
            <td>${escapeHtml(formatDisplayDate(it.import_date))}</td>
            <td>${escapeHtml(it.medicine_name)}</td>
            <td class="num"><strong>${it.quantity}</strong></td>
            <td><button type="button" class="btn btn-danger btn-sm btn-del-import" data-id="${it.id}">Xóa</button></td>
          </tr>`
        )
        .join("");
    } catch (err) {
      showToast(err.message, "error");
    }
  }

  function initDrugTab() {
    const today = todayISO();
    const firstOfMonth = today.slice(0, 8) + "01";
    document.getElementById("drugImportDate").value = today;
    document.getElementById("drugRangeStart").value = firstOfMonth;
    document.getElementById("drugRangeEnd").value = today;
    document.getElementById("remainderStart").value = firstOfMonth;
    document.getElementById("remainderEnd").value = today;

    const importDrugRowsEl = document.getElementById("importDrugRows");
    document.getElementById("btnAddImportDrugRow").addEventListener("click", () => {
      const row = addDrugRow(importDrugRowsEl);
      row.querySelector(".drug-row-select").focus();
    });

    document.getElementById("btnClearDrugImport").addEventListener("click", () => {
      resetDrugRows(importDrugRowsEl);
    });

    document.getElementById("btnSubmitDrugImport").addEventListener("click", async () => {
      const importDate = document.getElementById("drugImportDate").value || todayISO();
      const drugSer = serializeDrugRows(importDrugRowsEl, null, "");
      if (drugSer.error) {
        showToast(drugSer.error, "error");
        return;
      }
      if (!drugSer.text) {
        showToast("Vui lòng chọn ít nhất 1 loại thuốc và nhập số lượng trước khi lưu!", "error");
        return;
      }
      const btn = document.getElementById("btnSubmitDrugImport");
      btn.disabled = true;
      try {
        const res = await invokeBackend("import_drugs_batch", {
          import_date: importDate,
          raw_text: drugSer.text,
        });
        resetDrugRows(importDrugRowsEl);
        await loadRecentImports();
        await loadMedicines();
        showToast(`Đã nhập thành công ${res.inserted} dòng thuốc trong 1 giao dịch!`, "success");
      } catch (err) {
        showToast("Lỗi nhập thuốc: " + err.message, "error");
      } finally {
        btn.disabled = false;
      }
    });

    document.getElementById("recentImportsTbody").addEventListener("click", async (e) => {
      const btn = e.target.closest(".btn-del-import");
      if (!btn) return;
      if (!confirm("Xóa dòng nhập thuốc này?")) return;
      try {
        await invokeBackend("delete_drug_import", { id: Number(btn.dataset.id) });
        await loadRecentImports();
        showToast("Đã xóa dòng nhập thuốc!", "success");
      } catch (err) {
        showToast(err.message, "error");
      }
    });

    // Range Export Totals
    document.getElementById("btnCalcExportTotal").addEventListener("click", async () => {
      const start = document.getElementById("drugRangeStart").value;
      const end = document.getElementById("drugRangeEnd").value;
      if (!start || !end) return showToast("Vui lòng chọn Từ ngày và Đến ngày!", "error");
      try {
        const rows = await invokeBackend("drug_export_totals", { start_date: start, end_date: end });
        const box = document.getElementById("drugRangeResultBox");
        if (!rows || !rows.length) {
          box.innerHTML = `<p class="muted">Không tìm thấy dữ liệu thuốc xuất từ ${formatDisplayDate(start)} đến ${formatDisplayDate(end)}.</p>`;
          return;
        }
        box.innerHTML =
          `<h4>Tổng thuốc xuất (${formatDisplayDate(start)} – ${formatDisplayDate(end)})</h4>` +
          rows
            .map(
              (r) =>
                `<div class="mini-row"><span>${escapeHtml(r.medicine_name)}</span><strong>${r.total_quantity.toLocaleString("vi-VN")}</strong></div>`
            )
            .join("");
      } catch (err) {
        showToast(err.message, "error");
      }
    });

    // Range Export Detail List
    document.getElementById("btnCalcExportList").addEventListener("click", async () => {
      const start = document.getElementById("drugRangeStart").value;
      const end = document.getElementById("drugRangeEnd").value;
      if (!start || !end) return showToast("Vui lòng chọn Từ ngày và Đến ngày!", "error");
      try {
        const res = await invokeBackend("list_visits", {
          query: "",
          from_date: start,
          to_date: end,
          page: 1,
          page_size: 200,
        });
        const items = (res.items || []).filter((v) => v.drugs_text && v.drugs_text !== "Không");
        const box = document.getElementById("drugRangeResultBox");
        if (!items.length) {
          box.innerHTML = `<p class="muted">Không có đơn thuốc nào trong khoảng ngày này.</p>`;
          return;
        }
        box.innerHTML =
          `<h4>Chi tiết lượt xuất thuốc (${items.length} đơn đầu tiên)</h4>` +
          items
            .map(
              (v) =>
                `<div class="mini-row">
                  <div><strong>${formatDisplayDate(v.visit_date)}</strong> — ${escapeHtml(v.full_name)}<br/><span class="pre-wrap muted">${escapeHtml(v.drugs_text)}</span></div>
                </div>`
            )
            .join("");
      } catch (err) {
        showToast(err.message, "error");
      }
    });

    // Range Import Totals
    document.getElementById("btnCalcImportTotal").addEventListener("click", async () => {
      const start = document.getElementById("drugRangeStart").value;
      const end = document.getElementById("drugRangeEnd").value;
      if (!start || !end) return showToast("Vui lòng chọn Từ ngày và Đến ngày!", "error");
      try {
        const rows = await invokeBackend("drug_import_totals", { start_date: start, end_date: end });
        const box = document.getElementById("drugRangeResultBox");
        if (!rows || !rows.length) {
          box.innerHTML = `<p class="muted">Không có dữ liệu nhập thuốc từ ${formatDisplayDate(start)} đến ${formatDisplayDate(end)}.</p>`;
          return;
        }
        box.innerHTML =
          `<h4>Tổng thuốc nhập (${formatDisplayDate(start)} – ${formatDisplayDate(end)})</h4>` +
          rows
            .map(
              (r) =>
                `<div class="mini-row"><span>${escapeHtml(r.medicine_name)}</span><strong>${r.total_quantity.toLocaleString("vi-VN")}</strong></div>`
            )
            .join("");
      } catch (err) {
        showToast(err.message, "error");
      }
    });

    // Remainder Reconciliation (Single SQL CTE query — zero race condition!)
    document.getElementById("btnCalcRemainder").addEventListener("click", async () => {
      const start = document.getElementById("remainderStart").value;
      const end = document.getElementById("remainderEnd").value;
      if (!start || !end) return showToast("Vui lòng chọn Từ ngày và Đến ngày!", "error");
      try {
        const rows = await invokeBackend("drug_remainder", { start_date: start, end_date: end });
        const inEl = document.getElementById("remainderImportList");
        const outEl = document.getElementById("remainderExportList");
        const diffEl = document.getElementById("remainderDiffList");

        if (!rows || !rows.length) {
          inEl.innerHTML = outEl.innerHTML = diffEl.innerHTML = `<p class="muted">Không có phát sinh nhập/xuất trong khoảng ngày này.</p>`;
          return;
        }

        const inRows = rows.filter((r) => r.total_import > 0);
        const outRows = rows.filter((r) => r.total_export > 0);

        inEl.innerHTML = inRows.length
          ? inRows.map((r) => `<div class="mini-row"><span>${escapeHtml(r.medicine_name)}</span><strong>${r.total_import}</strong></div>`).join("")
          : `<p class="muted">Không có nhập thuốc</p>`;

        outEl.innerHTML = outRows.length
          ? outRows.map((r) => `<div class="mini-row"><span>${escapeHtml(r.medicine_name)}</span><strong>${r.total_export}</strong></div>`).join("")
          : `<p class="muted">Không có xuất thuốc</p>`;

        diffEl.innerHTML = rows
          .map((r) => {
            const cls = r.remainder < 0 ? "neg-val" : "pos-val";
            return `<div class="mini-row"><span>${escapeHtml(r.medicine_name)}</span><span class="${cls}">${r.remainder}</span></div>`;
          })
          .join("");
      } catch (err) {
        showToast(err.message, "error");
      }
    });
  }

  // -------------------- Tab 3: Monthly / Yearly Rollup Report --------------------
  async function loadMonthlyOrYearlyReport() {
    const mode = document.getElementById("reportMode").value;
    const monthVal = document.getElementById("reportMonth").value || currentMonthISO();
    const yearVal = document.getElementById("reportYear").value || todayISO().slice(0, 4);

    try {
      const rows = await invokeBackend("drug_period_report", {
        mode,
        period: mode === "month" ? monthVal : String(yearVal),
      });
      state.lastReportRows = rows || [];
      renderReportTable(state.lastReportRows);
    } catch (err) {
      showToast("Lỗi tải báo cáo: " + err.message, "error");
    }
  }

  function renderReportTable(rows) {
    const tbody = document.getElementById("reportTbody");
    let totalIn = 0;
    let totalOut = 0;
    rows.forEach((r) => {
      totalIn += r.total_import;
      totalOut += r.total_export;
    });
    document.getElementById("kpiMedCount").textContent = rows.length.toLocaleString("vi-VN");
    document.getElementById("kpiTotalIn").textContent = totalIn.toLocaleString("vi-VN");
    document.getElementById("kpiTotalOut").textContent = totalOut.toLocaleString("vi-VN");
    const balEl = document.getElementById("kpiBalance");
    const bal = totalIn - totalOut;
    balEl.textContent = bal.toLocaleString("vi-VN");
    balEl.className = "kpi-value " + (bal < 0 ? "neg-val" : "pos-val");

    if (!rows.length) {
      tbody.innerHTML = `<tr><td colspan="5" class="empty-cell">Chưa có phát sinh thuốc trong kỳ này</td></tr>`;
      return;
    }

    tbody.innerHTML = rows
      .map(
        (r, i) => `<tr>
          <td class="col-stt">${i + 1}</td>
          <td>${escapeHtml(r.medicine_name)}</td>
          <td class="num">${r.total_import.toLocaleString("vi-VN")}</td>
          <td class="num">${r.total_export.toLocaleString("vi-VN")}</td>
          <td class="num ${r.remainder < 0 ? "neg-val" : "pos-val"}">${r.remainder.toLocaleString("vi-VN")}</td>
        </tr>`
      )
      .join("");
  }

  function initReportTab() {
    document.getElementById("reportMonth").value = currentMonthISO();
    document.getElementById("reportYear").value = todayISO().slice(0, 4);

    const modeEl = document.getElementById("reportMode");
    modeEl.addEventListener("change", () => {
      const isMonth = modeEl.value === "month";
      document.getElementById("reportMonthWrap").classList.toggle("hidden", !isMonth);
      document.getElementById("reportYearWrap").classList.toggle("hidden", isMonth);
    });

    document.getElementById("btnLoadReport").addEventListener("click", loadMonthlyOrYearlyReport);

    document.getElementById("btnRebuildStats").addEventListener("click", async () => {
      try {
        await invokeBackend("rebuild_monthly_stats", {});
        await loadMonthlyOrYearlyReport();
        showToast("Đã đối soát và tính lại toàn bộ bảng tổng hợp tháng/năm!", "success");
      } catch (err) {
        showToast(err.message, "error");
      }
    });

    document.getElementById("btnExportReportCSV").addEventListener("click", () => {
      if (!state.lastReportRows.length) return showToast("Chưa có dữ liệu báo cáo để xuất!", "error");
      const mode = document.getElementById("reportMode").value;
      const period = mode === "month" ? document.getElementById("reportMonth").value : document.getElementById("reportYear").value;
      const lines = [["STT", "Tên thuốc", "Tổng nhập", "Tổng xuất", "Chênh lệch (Dư)"]];
      state.lastReportRows.forEach((r, idx) => {
        lines.push([idx + 1, r.medicine_name, r.total_import, r.total_export, r.remainder]);
      });
      downloadCSV(lines, `bao_cao_thuoc_${period}.csv`);
    });
  }

  // -------------------- Tab 4: Settings, CSV Import/Export, Backup, Medicines --------------------
  async function loadSystemInfo() {
    try {
      const info = await invokeBackend("system_info", {});
      document.getElementById("infoDbPath").textContent = info.db_path || "-";
      const jsonDirEl = document.getElementById("infoJsonDir");
      if (jsonDirEl) jsonDirEl.textContent = info.json_dir || "-";
      const jsonFilesEl = document.getElementById("infoJsonFiles");
      if (jsonFilesEl) jsonFilesEl.textContent = (info.json_file_count || 0).toLocaleString("vi-VN");
      document.getElementById("infoPatientCount").textContent = (info.patient_count || 0).toLocaleString("vi-VN");
      document.getElementById("infoVisitCount").textContent = (info.visit_count || 0).toLocaleString("vi-VN");
      document.getElementById("infoPrescCount").textContent = (info.prescription_count || 0).toLocaleString("vi-VN");
      document.getElementById("infoLocCount").textContent = (info.location_count || 0).toLocaleString("vi-VN");
      document.getElementById("runtimeInfo").textContent =
        `${info.engine || "SQLite Offline"} • ${(info.visit_count || 0).toLocaleString("vi-VN")} lượt khám • SQLite + JSON tháng/năm`;
    } catch (err) {
      console.error(err);
    }
  }

  function renderMedicinesTable() {
    const tbody = document.getElementById("medicinesTbody");
    if (!state.medicines.length) {
      tbody.innerHTML = `<tr><td colspan="3" class="empty-cell">Chưa có danh mục thuốc</td></tr>`;
      return;
    }
    tbody.innerHTML = state.medicines
      .map(
        (m, idx) => `<tr>
          <td class="col-stt">${idx + 1}</td>
          <td>${escapeHtml(m.name)}</td>
          <td class="col-act">
            <button type="button" class="btn btn-outline btn-sm btn-rename-med" data-id="${m.id}" data-name="${escapeHtml(m.name)}">Đổi tên</button>
          </td>
        </tr>`
      )
      .join("");
  }

  function initSettingsTab() {
    document.getElementById("btnBackupNow").addEventListener("click", async () => {
      try {
        const res = await invokeBackend("backup_database", {});
        showToast("Đã sao lưu DB tại: " + res.backup_path, "success");
      } catch (err) {
        showToast("Lỗi sao lưu: " + err.message, "error");
      }
    });

    const syncJsonBtn = document.getElementById("btnSyncAllJson");
    if (syncJsonBtn) {
      syncJsonBtn.addEventListener("click", async () => {
        syncJsonBtn.disabled = true;
        try {
          const res = await invokeBackend("sync_all_json", {});
          await loadSystemInfo();
          showToast(`Đã đồng bộ ${res.files_written} file JSON theo tháng/năm!`, "success");
        } catch (err) {
          showToast("Lỗi đồng bộ JSON: " + err.message, "error");
        } finally {
          syncJsonBtn.disabled = false;
        }
      });
    }

    const exportEncBtn = document.getElementById("btnExportEncrypted");
    if (exportEncBtn) {
      exportEncBtn.addEventListener("click", async () => {
        const pw = prompt("Nhập mật khẩu để mã hóa AES-256 toàn bộ dữ liệu bệnh nhân (ghi nhớ mật khẩu này để mở trên máy khác):");
        if (!pw || pw.trim().length < 4) {
          if (pw !== null) showToast("Mật khẩu cần ít nhất 4 ký tự!", "error");
          return;
        }
        exportEncBtn.disabled = true;
        try {
          const res = await invokeBackend("export_encrypted_bundle", { password: pw.trim() });
          showToast("Đã mã hóa AES-256 thành công tại: " + res.enc_path, "success");
        } catch (err) {
          showToast("Lỗi mã hóa: " + err.message, "error");
        } finally {
          exportEncBtn.disabled = false;
        }
      });
    }

    const openUnlockBtn = document.getElementById("btnOpenUnlockModal");
    if (openUnlockBtn) {
      openUnlockBtn.addEventListener("click", () => openUnlockModal());
    }

    document.getElementById("btnExportAllCSV").addEventListener("click", () => exportVisitsCSV(true));

    document.getElementById("btnAddMedicine").addEventListener("click", async () => {
      const input = document.getElementById("newMedName");
      const name = input.value.trim();
      if (!name) return showToast("Nhập tên thuốc trước!", "error");
      try {
        await invokeBackend("add_medicine", { name });
        input.value = "";
        await loadMedicines();
        renderMedicinesTable();
        showToast("Đã thêm thuốc mới: " + name, "success");
      } catch (err) {
        showToast(err.message, "error");
      }
    });

    document.getElementById("medicinesTbody").addEventListener("click", async (e) => {
      const btn = e.target.closest(".btn-rename-med");
      if (!btn) return;
      const id = Number(btn.dataset.id);
      const oldName = btn.dataset.name;
      const newName = prompt("Nhập tên thuốc mới:", oldName);
      if (!newName || newName.trim() === oldName) return;
      try {
        await invokeBackend("rename_medicine", { id, name: newName.trim() });
        await loadMedicines();
        renderMedicinesTable();
        showToast("Đã cập nhật tên thuốc!", "success");
      } catch (err) {
        showToast(err.message, "error");
      }
    });

    document.getElementById("btnImportCSV").addEventListener("click", async () => {
      const fileInput = document.getElementById("csvFileInput");
      const file = fileInput.files && fileInput.files[0];
      if (!file) return showToast("Vui lòng chọn file .csv tải từ Google Sheet!", "error");
      const btn = document.getElementById("btnImportCSV");
      btn.disabled = true;
      btn.textContent = "Đang nhập...";
      try {
        const csvText = await file.text();
        const res = await invokeBackend("import_visits_csv", { csv_text: csvText });
        document.getElementById("importResult").textContent =
          `Hoàn tất! Đã nhập ${res.imported} lượt khám, bỏ qua ${res.skipped} dòng trống/lỗi.`;
        await loadVisits();
        await loadMedicines();
        await loadSystemInfo();
        showToast(`Import thành công ${res.imported} lượt khám!`, "success");
      } catch (err) {
        showToast("Lỗi Import CSV: " + err.message, "error");
      } finally {
        btn.disabled = false;
        btn.textContent = "Nhập dữ liệu CSV";
      }
    });
  }

  // -------------------- CSV Download Helpers --------------------
  function csvCell(val) {
    const s = String(val == null ? "" : val).replace(/"/g, '""');
    return `"${s}"`;
  }

  function downloadCSV(rows, filename) {
    const bom = "\uFEFF";
    const content = bom + rows.map((r) => r.map(csvCell).join(",")).join("\r\n");
    const blob = new Blob([content], { type: "text/csv;charset=utf-8;" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = filename;
    document.body.appendChild(a);
    a.click();
    a.remove();
    URL.revokeObjectURL(url);
  }

  async function exportVisitsCSV(allRecords) {
    try {
      const res = await invokeBackend("list_visits", {
        query: allRecords ? "" : document.getElementById("tableSearch").value.trim(),
        from_date: allRecords ? "" : document.getElementById("filterFromDate").value,
        to_date: allRecords ? "" : document.getElementById("filterToDate").value,
        page: 1,
        page_size: allRecords ? 100000 : state.pageSize,
      });
      const items = res.items || [];
      const rows = [["Ngày khám", "Số điện thoại", "Họ và tên", "Năm sinh", "Địa chỉ", "Khám bệnh", "Thuốc", "Phác đồ"]];
      items.forEach((v) => {
        rows.push([
          formatDisplayDate(v.visit_date),
          v.phone,
          v.full_name,
          v.birth_year,
          v.address,
          v.symptoms,
          v.drugs_text,
          v.protocol,
        ]);
      });
      downloadCSV(rows, allRecords ? `toan_bo_benh_nhan_${todayISO()}.csv` : `danh_sach_loc_${todayISO()}.csv`);
      showToast(`Đã xuất ${items.length} dòng ra file CSV!`, "success");
    } catch (err) {
      showToast("Lỗi xuất CSV: " + err.message, "error");
    }
  }

  function openUnlockModal() {
    const errEl = document.getElementById("unlockError");
    if (errEl) errEl.textContent = "";
    const pwEl = document.getElementById("unlockPassword");
    if (pwEl) pwEl.value = "";
    document.getElementById("unlockModal").classList.remove("hidden");
    setTimeout(() => { if (pwEl) pwEl.focus(); }, 60);
  }

  function closeUnlockModal() {
    document.getElementById("unlockModal").classList.add("hidden");
  }

  function initUnlockModal() {
    const closeBtn = document.getElementById("btnCloseUnlockModal");
    const skipBtn = document.getElementById("btnSkipUnlock");
    const backdrop = document.getElementById("unlockModalBackdrop");
    const form = document.getElementById("unlockForm");
    if (!form) return;
    closeBtn.addEventListener("click", closeUnlockModal);
    skipBtn.addEventListener("click", closeUnlockModal);
    backdrop.addEventListener("click", closeUnlockModal);

    form.addEventListener("submit", async (e) => {
      e.preventDefault();
      const pw = document.getElementById("unlockPassword").value.trim();
      const errEl = document.getElementById("unlockError");
      const btn = document.getElementById("btnSubmitUnlock");
      if (!pw) return;
      errEl.textContent = "";
      btn.disabled = true;
      btn.textContent = "Đang giải mã...";
      try {
        const res = await invokeBackend("unlock_encrypted_bundle", { password: pw });
        closeUnlockModal();
        await Promise.all([loadLocations(), loadMedicines(), loadCombos(), loadSymptomKeywords(), loadSystemInfo()]);
        state.page = 1;
        await loadVisits();
        showToast(`Giải mã thành công! Đã nạp ${(res.visit_count || 0).toLocaleString("vi-VN")} lượt khám.`, "success");
      } catch (err) {
        errEl.textContent = err.message || "Giải mã thất bại! Kiểm tra lại mật khẩu.";
      } finally {
        btn.disabled = false;
        btn.textContent = "Giải mã & Mở dữ liệu";
      }
    });
  }

  // -------------------- Initial Bootstrap --------------------
  async function loadLocations() {
    state.locations = (await invokeBackend("list_locations", {})) || [];
  }

  async function loadMedicines() {
    state.medicines = (await invokeBackend("list_medicines", {})) || [];
    refreshAllDrugSelects();
  }

  async function loadCombos() {
    state.combos = (await invokeBackend("list_drug_combos", {})) || [];
    renderAllComboBars();
  }

  async function loadSymptomKeywords() {
    state.symptomKeywords = (await invokeBackend("list_symptom_keywords", {})) || [];
    if (symptomControllers.create) symptomControllers.create.refreshKeywords();
    if (symptomControllers.edit) symptomControllers.edit.refreshKeywords();
    renderSymptomKeywordsTable();
  }

  function renderSymptomKeywordsTable() {
    const tbody = document.getElementById("symptomKeywordsTbody");
    if (!tbody) return;
    const filterKind = (document.getElementById("kwFilterKind") || {}).value || "all";
    const list = (state.symptomKeywords || []).filter((k) => filterKind === "all" || k.kind === filterKind);
    if (!list.length) {
      tbody.innerHTML = `<tr><td colspan="4" class="empty-cell">Chưa có từ khóa nào.</td></tr>`;
      return;
    }
    const kindLabels = { method: "Phương pháp", organ: "Cơ quan / Bệnh" };
    tbody.innerHTML = list
      .map(
        (kw, idx) => `<tr>
          <td class="col-stt">${idx + 1}</td>
          <td>${escapeHtml(kindLabels[kw.kind] || kw.kind)}</td>
          <td>
            <span class="sym-chip sym-chip-${escapeHtml(kw.category || "organ")}" style="cursor:default;">${escapeHtml(kw.label)}</span>
            ${kw.is_auto ? `<span class="kw-auto-badge" title="Hệ thống tự học khi xuất hiện ≥ 2 lượt khám">Tự học</span>` : ""}
          </td>
          <td class="col-act">
            <button type="button" class="btn btn-secondary btn-sm btn-edit-kw" data-id="${kw.id}">Sửa</button>
            <button type="button" class="btn btn-danger btn-sm btn-del-kw" data-id="${kw.id}">Xóa</button>
          </td>
        </tr>`
      )
      .join("");
  }

  function initSymptomKeywordManager() {
    const kindSel = document.getElementById("kwKindSelect");
    const catWrap = document.getElementById("kwCategoryWrap");
    const catSel = document.getElementById("kwCategorySelect");
    const labelIn = document.getElementById("kwLabelInput");
    const sortIn = document.getElementById("kwSortInput");
    const editIdIn = document.getElementById("kwEditId");
    const heading = document.getElementById("kwFormHeading");
    const filterKind = document.getElementById("kwFilterKind");
    const tbody = document.getElementById("symptomKeywordsTbody");
    const minedPanel = document.getElementById("minedKeywordsPanel");
    const minedList = document.getElementById("minedKeywordsList");
    if (!kindSel || !tbody) return;

    function syncCatVis() {
      if (catWrap) catWrap.style.opacity = kindSel.value === "method" ? "0.45" : "1";
      if (catSel) catSel.disabled = kindSel.value === "method";
    }
    kindSel.addEventListener("change", syncCatVis);
    syncCatVis();

    function resetEditor() {
      editIdIn.value = "0";
      kindSel.value = "organ";
      catSel.value = "organ";
      labelIn.value = "";
      sortIn.value = "100";
      heading.textContent = "Thêm / Chỉnh sửa Từ khóa";
      syncCatVis();
    }

    document.getElementById("btnResetSymptomKeyword").addEventListener("click", resetEditor);
    filterKind.addEventListener("change", renderSymptomKeywordsTable);

    document.getElementById("btnSaveSymptomKeyword").addEventListener("click", async () => {
      const label = labelIn.value.trim();
      if (!label) return showToast("Vui lòng nhập tên từ khóa!", "error");
      try {
        await invokeBackend("save_symptom_keyword", {
          id: Number(editIdIn.value) || 0,
          kind: kindSel.value,
          label,
          category: kindSel.value === "method" ? "method" : catSel.value,
          sort_order: parseInt(sortIn.value, 10) || 100,
        });
        resetEditor();
        await loadSymptomKeywords();
        showToast("Đã lưu từ khóa thành công!", "success");
      } catch (err) {
        showToast("Lỗi lưu từ khóa: " + err.message, "error");
      }
    });

    tbody.addEventListener("click", async (e) => {
      const editBtn = e.target.closest(".btn-edit-kw");
      if (editBtn) {
        const kw = (state.symptomKeywords || []).find((x) => x.id === Number(editBtn.dataset.id));
        if (!kw) return;
        editIdIn.value = String(kw.id);
        kindSel.value = kw.kind || "organ";
        catSel.value = kw.category === "method" ? "organ" : (kw.category || "organ");
        labelIn.value = kw.label || "";
        sortIn.value = String(kw.sort_order || 100);
        heading.textContent = `Đang sửa từ khóa: ${kw.label}`;
        syncCatVis();
        labelIn.focus();
        return;
      }
      const delBtn = e.target.closest(".btn-del-kw");
      if (delBtn) {
        const id = Number(delBtn.dataset.id);
        if (!confirm("Ẩn/xóa từ khóa này khỏi màn hình chọn nhanh? (Hệ thống sẽ không tự thêm lại từ khóa đã xóa)")) return;
        try {
          await invokeBackend("delete_symptom_keyword", { id });
          await loadSymptomKeywords();
          showToast("Đã xóa từ khóa!", "success");
        } catch (err) {
          showToast(err.message, "error");
        }
      }
    });

    document.getElementById("btnMineSymptomKeywords").addEventListener("click", async () => {
      try {
        const mined = (await invokeBackend("mine_symptom_keywords", { min_count: 2, limit: 50 })) || [];
        minedPanel.classList.remove("hidden");
        if (!mined.length) {
          minedList.innerHTML = `<p class="muted">Chưa tìm thấy từ khóa bệnh lặp lại (≥ 2 lượt) trong sổ khám.</p>`;
          return;
        }
        minedList.innerHTML = mined
          .map(
            (m, i) => `<div class="mini-row" style="align-items:center;">
              <div>
                <span class="sym-chip sym-chip-${escapeHtml(m.category || "organ")}" style="cursor:default;">${escapeHtml(m.label)}</span>
                <span class="muted small-text" style="margin-left:6px;">(${m.count} lượt khám)</span>
              </div>
              <div>
                ${
                  m.in_keywords
                    ? `<span class="badge-pill" style="font-size:11px;">Đã có sẵn</span>`
                    : `<button type="button" class="btn btn-primary btn-sm btn-add-mined-kw" data-idx="${i}">+ Thêm ngay</button>`
                }
              </div>
            </div>`
          )
          .join("");

        minedList.querySelectorAll(".btn-add-mined-kw").forEach((btn) => {
          btn.addEventListener("click", async () => {
            const item = mined[Number(btn.dataset.idx)];
            if (!item) return;
            try {
              await invokeBackend("save_symptom_keyword", {
                id: 0,
                kind: "organ",
                label: item.label,
                category: item.category || "organ",
                sort_order: 150,
              });
              await loadSymptomKeywords();
              btn.outerHTML = `<span class="badge-pill" style="font-size:11px;">Đã thêm ✓</span>`;
              showToast(`Đã thêm từ khóa "${item.label}" vào khung chọn nhanh!`, "success");
            } catch (err) {
              showToast(err.message, "error");
            }
          });
        });
      } catch (err) {
        showToast("Lỗi quét từ khóa: " + err.message, "error");
      }
    });
  }

  async function bootstrap() {
    initTabs();
    symptomControllers.create = createSymptomBuilderController(
      document.getElementById("createSymptomPanel"),
      document.getElementById("examine"),
      { idPrefix: "createSym", isCreateForm: true }
    );
    symptomControllers.edit = createSymptomBuilderController(
      document.getElementById("editSymptomPanel"),
      document.getElementById("editExamine"),
      { idPrefix: "editSym", isCreateForm: false }
    );
    initPatientSearch();
    initPatientForm();
    initTableControls();
    initEditModal();
    initImageModal();
    initUnlockModal();
    initDrugTab();
    initReportTab();
    initSettingsTab();
    initComboManager();
    initSymptomKeywordManager();

    try {
      const info = await invokeBackend("system_info", {});
      await Promise.all([loadLocations(), loadMedicines(), loadCombos(), loadSymptomKeywords(), loadSystemInfo()]);
      attachAddressAutocomplete(document.getElementById("address"), document.getElementById("addressDropdown"));
      attachAddressAutocomplete(document.getElementById("editAddress"), document.getElementById("editAddressDropdown"));
      resetDrugRows(document.getElementById("createDrugRows"));
      resetDrugRows(document.getElementById("importDrugRows"));
      resetDrugRows(document.getElementById("comboEditorRows"));
      await loadVisits();
      // Auto-prompt to unlock clinic_data.enc when opening on a new PC with 0 visits yet
      if (info && info.has_encrypted_bundle && (info.visit_count || 0) === 0) {
        openUnlockModal();
      }
    } catch (err) {
      showToast("Lỗi khởi tạo ứng dụng: " + err.message, "error");
    }
  }

  document.addEventListener("DOMContentLoaded", bootstrap);
})();
