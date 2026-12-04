// Application : relie les éditeurs au serveur, affiche le code et l'aperçu.
window.MermaidEditor = window.MermaidEditor || {};

(function (namespace) {
  "use strict";

  const API_URL = "/api/code";
  const DEBOUNCE_MS = 140;
  const PREVIEW_ID_PREFIX = "apercu-";

  const state = {
    type: "flowchart",
    tables: {},
    graphs: {},
    code: ""
  };

  const elements = {
    typeSelect: document.getElementById("type-select"),
    hint: document.getElementById("type-hint"),
    canvasHost: document.getElementById("canvas-host"),
    tableHost: document.getElementById("table-host"),
    canvasTools: document.getElementById("canvas-tools"),
    direction: document.getElementById("direction-select"),
    addNode: document.getElementById("add-node"),
    deleteSelection: document.getElementById("delete-selection"),
    inspector: document.getElementById("inspector"),
    inspectorTitle: document.getElementById("inspector-title"),
    inspectorFields: document.getElementById("inspector-fields"),
    code: document.getElementById("code"),
    status: document.getElementById("status"),
    preview: document.getElementById("preview"),
    copy: document.getElementById("copy-code"),
    download: document.getElementById("download-code")
  };

  let editor = null;
  let table = null;
  let timer = null;
  let previewTimer = null;
  let controller = null;
  let mermaidPromise = null;
  let previewCounter = 0;

  /* ------------------------------------------------------------------ */
  /* Données conservées d'un type à l'autre                              */
  /* ------------------------------------------------------------------ */

  function tableData(type) {
    if (!state.tables[type]) {
      state.tables[type] = namespace.initialData(namespace.types[type]);
    }
    return state.tables[type];
  }

  function graphModel(type) {
    if (!state.graphs[type]) {
      const defaults = namespace.types[type].defaults || {};
      state.graphs[type] = {
        direction: defaults.direction || "TD",
        nodes: JSON.parse(JSON.stringify(defaults.nodes || [])),
        edges: JSON.parse(JSON.stringify(defaults.edges || [])),
        positions: {}
      };
    }
    return state.graphs[type];
  }

  /* ------------------------------------------------------------------ */
  /* Interface                                                           */
  /* ------------------------------------------------------------------ */

  function setStatus(message, isError) {
    elements.status.textContent = message;
    elements.status.classList.toggle("is-error", Boolean(isError));
  }

  function renderInspector(selection) {
    const config = namespace.types[state.type];
    elements.inspectorFields.replaceChildren();
    const isGraph = config.mode === "graph";
    elements.inspector.hidden = !isGraph || !selection;
    elements.deleteSelection.disabled = !selection;

    if (!selection || !isGraph) {
      return;
    }

    if (selection.kind === "node") {
      elements.inspectorTitle.textContent = "Nœud";
      const node = editor.getSelectedNode();
      if (!node) {
        return;
      }
      elements.inspectorFields.appendChild(
        namespace.buildField({ key: "label", label: "Libellé", type: "text" }, node.label, function (value) {
          editor.updateLabel(value);
          schedule();
        })
      );
      (config.nodeFields || []).forEach(function (field) {
        const current = node.extra ? node.extra[field.key] : undefined;
        elements.inspectorFields.appendChild(
          namespace.buildField(field, current, function (value) {
            editor.updateExtra(field.key, value);
            schedule();
          })
        );
      });
      return;
    }

    elements.inspectorTitle.textContent = "Lien";
    const edge = editor.getSelectedEdge();
    if (!edge) {
      return;
    }
    elements.inspectorFields.appendChild(
      namespace.buildField({ key: "label", label: "Libellé du lien", type: "text" }, edge.label, function (value) {
        editor.updateLabel(value);
        schedule();
      })
    );
    (config.edgeFields || []).forEach(function (field) {
      const current = edge.extra ? edge.extra[field.key] : undefined;
      elements.inspectorFields.appendChild(
        namespace.buildField(field, current, function (value) {
          editor.updateExtra(field.key, value);
          schedule();
        })
      );
    });
  }

  function selectType(type) {
    if (namespace.types[state.type] && namespace.types[state.type].mode === "graph" && editor) {
      state.graphs[state.type] = editor.getModel();
    }

    state.type = type;
    const config = namespace.types[type];
    elements.typeSelect.value = type;
    elements.hint.textContent = config.hint || "";

    if (config.mode === "graph") {
      elements.canvasHost.hidden = false;
      elements.tableHost.hidden = true;
      elements.canvasTools.hidden = false;
      const model = graphModel(type);
      elements.direction.value = model.direction || "TD";
      elements.direction.disabled = Boolean(config.mindmap);
      editor.load(config, model);
      renderInspector(null);
    } else {
      elements.canvasHost.hidden = true;
      elements.tableHost.hidden = false;
      elements.canvasTools.hidden = true;
      elements.inspector.hidden = true;
      elements.deleteSelection.disabled = true;
      table.load(config, tableData(type));
    }

    schedule();
  }

  /* ------------------------------------------------------------------ */
  /* Génération                                                          */
  /* ------------------------------------------------------------------ */

  function schedule() {
    if (timer) {
      clearTimeout(timer);
    }
    timer = setTimeout(generate, DEBOUNCE_MS);
  }

  function currentSource() {
    if (namespace.types[state.type].mode === "graph") {
      return { graph: editor.getModel() };
    }
    return { table: tableData(state.type) };
  }

  async function generate() {
    if (!editor) {
      return;
    }
    if (controller) {
      controller.abort();
    }
    controller = new AbortController();

    const payload = namespace.buildPayload(state.type, currentSource());
    setStatus("Génération…");

    try {
      const response = await fetch(API_URL, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(payload),
        signal: controller.signal
      });
      const body = await response.json().catch(function () {
        return null;
      });

      if (!response.ok) {
        setStatus(body && body.error ? body.error : "Le serveur a refusé le diagramme.", true);
        return;
      }

      state.code = body.code;
      // Ne pas réécrire le champ si le contenu est identique : cela
      // replacerait le curseur à zéro à chaque modification de l'éditeur.
      if (elements.code.value !== state.code) {
        elements.code.value = state.code;
      }
      setStatus("Code à jour.");
      renderPreview();
    } catch (error) {
      if (error && error.name === "AbortError") {
        return;
      }
      setStatus("Le serveur ne répond pas : vérifiez qu'il est démarré.", true);
    }
  }

  function loadMermaid() {
    if (!mermaidPromise) {
      mermaidPromise = import("https://cdn.jsdelivr.net/npm/mermaid@11/dist/mermaid.esm.min.mjs")
        .then(function (module) {
          module.default.initialize({
            startOnLoad: false,
            securityLevel: "strict",
            theme: "default"
          });
          return module.default;
        })
        .catch(function () {
          return null;
        });
    }
    return mermaidPromise;
  }

  /** Signale une syntaxe invalide par une pastille discrète. */
  function showSyntaxWarning() {
    clearSyntaxWarning();
    const badge = document.createElement("span");
    badge.id = "preview-error";
    badge.className = "preview-error";
    badge.setAttribute("role", "status");
    badge.textContent = "Syntaxe invalide";
    elements.preview.appendChild(badge);
  }

  function clearSyntaxWarning() {
    const badge = document.getElementById("preview-error");
    if (badge) {
      badge.remove();
    }
  }

  /**
   * Retire les nœuds que mermaid laisse dans <body> après un rendu raté.
   * On se limite aux enfants directs du corps de page pour ne pas effacer
   * l'aperçu déjà affiché.
   */
  function removeStrayNodes(id) {
    ["d" + id, id].forEach(function (candidate) {
      const node = document.getElementById(candidate);
      if (node && node.parentNode === document.body) {
        node.remove();
      }
    });
  }

  /** Attend la fin de la frappe avant de redessiner l'aperçu. */
  function schedulePreview() {
    if (previewTimer) {
      clearTimeout(previewTimer);
    }
    previewTimer = setTimeout(renderPreview, DEBOUNCE_MS);
  }

  async function renderPreview() {
    if (!state.code) {
      elements.preview.replaceChildren();
      return;
    }
    const mermaid = await loadMermaid();
    if (!mermaid) {
      elements.preview.textContent = "Aperçu indisponible : mermaid.js n'a pas pu être chargé.";
      return;
    }

    // Valider avant de dessiner : sur un code invalide, `render` insère son
    // propre visuel « Syntax error » en pleine page (comportement de mermaid).
    const valid = await mermaid.parse(state.code, { suppressErrors: true }).catch(function () {
      return false;
    });
    if (!valid) {
      showSyntaxWarning();
      return;
    }

    previewCounter += 1;
    const id = PREVIEW_ID_PREFIX + previewCounter;
    try {
      const result = await mermaid.render(id, state.code);
      elements.preview.innerHTML = result.svg;
      clearSyntaxWarning();
    } catch (error) {
      removeStrayNodes(id);
      showSyntaxWarning();
    }
  }

  /* ------------------------------------------------------------------ */
  /* Démarrage                                                           */
  /* ------------------------------------------------------------------ */

  function init() {
    table = namespace.createTableEditor(elements.tableHost, { onChange: schedule });
    editor = namespace.createGraphEditor(elements.canvasHost, {
      onChange: schedule,
      onSelect: renderInspector
    });

    namespace.typeOrder.forEach(function (key) {
      const option = document.createElement("option");
      option.value = key;
      option.textContent = namespace.types[key].label;
      elements.typeSelect.appendChild(option);
    });

    elements.typeSelect.addEventListener("change", function () {
      selectType(elements.typeSelect.value);
    });

    // Le code est éditable : la frappe devient la source de l'aperçu, sans
    // repasser par le serveur ni écraser le contenu de l'éditeur visuel.
    elements.code.addEventListener("input", function () {
      state.code = elements.code.value;
      setStatus("Code modifié.");
      schedulePreview();
    });

    elements.direction.addEventListener("change", function () {
      editor.setDirection(elements.direction.value);
      schedule();
    });

    elements.addNode.addEventListener("click", function () {
      editor.addNode();
    });

    elements.deleteSelection.addEventListener("click", function () {
      editor.deleteSelection();
    });

    document.querySelectorAll(".tab").forEach(function (tab) {
      tab.addEventListener("click", function () {
        document.querySelectorAll(".tab").forEach(function (other) {
          const active = other === tab;
          other.classList.toggle("is-active", active);
          other.setAttribute("aria-selected", active ? "true" : "false");
        });
        document.querySelectorAll(".tab-panel").forEach(function (panel) {
          panel.hidden = panel.dataset.panel !== tab.dataset.tab;
        });
        if (tab.dataset.tab === "preview") {
          renderPreview();
        }
      });
    });

    elements.copy.addEventListener("click", async function () {
      try {
        await navigator.clipboard.writeText(state.code);
        setStatus("Code copié dans le presse-papiers.");
      } catch (error) {
        setStatus("Copie impossible : sélectionnez le code puis Ctrl+C.", true);
      }
    });

    elements.download.addEventListener("click", function () {
      const blob = new Blob([state.code], { type: "text/plain;charset=utf-8" });
      const url = URL.createObjectURL(blob);
      const link = document.createElement("a");
      link.href = url;
      link.download = state.type + ".mmd";
      link.click();
      URL.revokeObjectURL(url);
    });

    document.addEventListener("keydown", function (event) {
      if (event.key !== "Delete" && event.key !== "Backspace") {
        return;
      }
      const tag = event.target && event.target.tagName ? event.target.tagName.toLowerCase() : "";
      if (tag === "input" || tag === "textarea" || tag === "select") {
        return;
      }
      if (namespace.types[state.type].mode !== "graph") {
        return;
      }
      event.preventDefault();
      editor.deleteSelection();
    });

    selectType("flowchart");
  }

  init();
})(window.MermaidEditor);
