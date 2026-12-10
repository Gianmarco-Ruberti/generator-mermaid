// Éditeur de listes : chaque type tabulaire décrit ses champs dans types.js et
// cet éditeur génère les formulaires correspondants.
window.MermaidEditor = window.MermaidEditor || {};

(function (namespace) {
  "use strict";

  const tr = function (text) {
    return namespace.t ? namespace.t(text) : text;
  };

  function defaultValue(field) {
    if (field.type === "bool") {
      return false;
    }
    if (field.type === "number") {
      return 0;
    }
    if (field.type === "list") {
      return [];
    }
    if (field.type === "select") {
      return field.options[0][0];
    }
    return "";
  }

  /** Construit un champ de formulaire et branche sa mise à jour. */
  function buildField(field, value, onInput) {
    const wrapper = document.createElement("div");
    wrapper.className = "form-field";
    const label = document.createElement("span");
    label.textContent = tr(field.label || "");
    wrapper.appendChild(label);

    let input;
    if (field.type === "select") {
      input = document.createElement("select");
      field.options.forEach(function (option) {
        const item = document.createElement("option");
        item.value = option[0];
        item.textContent = tr(option[1]);
        input.appendChild(item);
      });
      input.value = value === undefined || value === null ? String(defaultValue(field)) : String(value);
      input.addEventListener("change", function () {
        onInput(input.value);
      });
    } else if (field.type === "textarea") {
      input = document.createElement("textarea");
      input.value = value === undefined || value === null ? "" : String(value);
      if (field.placeholder) {
        input.placeholder = field.placeholder;
      }
      input.addEventListener("input", function () {
        onInput(input.value);
      });
    } else if (field.type === "bool") {
      input = document.createElement("input");
      input.type = "checkbox";
      input.checked = Boolean(value);
      input.addEventListener("change", function () {
        onInput(input.checked);
      });
    } else if (field.type === "number") {
      input = document.createElement("input");
      input.type = "number";
      input.step = "any";
      input.value = value === undefined || value === null ? "" : String(value);
      input.addEventListener("input", function () {
        onInput(input.value === "" ? 0 : Number(input.value));
      });
    } else if (field.type === "list") {
      input = document.createElement("input");
      input.type = "text";
      input.value = Array.isArray(value) ? value.join(", ") : value === undefined || value === null ? "" : String(value);
      if (field.placeholder) {
        input.placeholder = field.placeholder;
      }
      input.addEventListener("input", function () {
        onInput(
          input.value
            .split(",")
            .map(function (item) {
              return item.trim();
            })
            .filter(function (item) {
              return item !== "";
            })
        );
      });
    } else {
      input = document.createElement("input");
      input.type = "text";
      input.value = value === undefined || value === null ? "" : String(value);
      if (field.placeholder) {
        input.placeholder = field.placeholder;
      }
      input.addEventListener("input", function () {
        onInput(input.value);
      });
    }

    wrapper.appendChild(input);
    return wrapper;
  }

  /** Données initiales d'un type tabulaire, recopiées depuis les exemples. */
  function initialData(config) {
    const header = {};
    (config.header || []).forEach(function (field) {
      header[field.key] = field.default !== undefined ? field.default : defaultValue(field);
    });
    if (config.defaults && config.defaults.header) {
      Object.keys(config.defaults.header).forEach(function (key) {
        header[key] = config.defaults.header[key];
      });
    }
    const rows = {};
    config.sections.forEach(function (section) {
      const provided =
        config.defaults && config.defaults.rows ? config.defaults.rows[section.key] : null;
      rows[section.key] = provided ? JSON.parse(JSON.stringify(provided)) : [];
    });
    return { header: header, rows: rows };
  }

  function create(host, callbacks) {
    const notify = callbacks && callbacks.onChange ? callbacks.onChange : function () {};
    let config = null;
    let data = null;

    function sectionFields(section, row) {
      if (section.variantKey) {
        const variant = section.variants[row[section.variantKey]];
        return variant ? variant.fields : [];
      }
      return section.fields;
    }

    function rowTools(section, row, index) {
      const tools = document.createElement("div");
      tools.className = "row-tools";

      const moveUp = document.createElement("button");
      moveUp.type = "button";
      moveUp.className = "icon-button";
      moveUp.textContent = "↑";
      moveUp.title = tr("Monter");
      moveUp.disabled = index === 0;
      moveUp.addEventListener("click", function () {
        const rows = data.rows[section.key];
        const previous = rows[index - 1];
        rows[index - 1] = row;
        rows[index] = previous;
        notify();
        render();
      });
      tools.appendChild(moveUp);

      const moveDown = document.createElement("button");
      moveDown.type = "button";
      moveDown.className = "icon-button";
      moveDown.textContent = "↓";
      moveDown.title = tr("Descendre");
      moveDown.disabled = index === data.rows[section.key].length - 1;
      moveDown.addEventListener("click", function () {
        const rows = data.rows[section.key];
        const next = rows[index + 1];
        rows[index + 1] = row;
        rows[index] = next;
        notify();
        render();
      });
      tools.appendChild(moveDown);

      const remove = document.createElement("button");
      remove.type = "button";
      remove.className = "icon-button";
      remove.textContent = "×";
      remove.title = tr("Supprimer");
      remove.addEventListener("click", function () {
        data.rows[section.key].splice(index, 1);
        notify();
        render();
      });
      tools.appendChild(remove);

      return tools;
    }

    function buildRow(section, row, index) {
      const wrapper = document.createElement("div");
      wrapper.className = "table-row";
      const fields = sectionFields(section, row);
      const columns = fields.length + (section.variantKey ? 1 : 0);
      wrapper.style.gridTemplateColumns = "repeat(" + columns + ", minmax(0, 1fr)) auto";

      if (section.variantKey) {
        const variants = section.variants;
        const variantField = {
          key: section.variantKey,
          label: tr("Type"),
          type: "select",
          options: Object.keys(variants).map(function (key) {
            return [key, tr(variants[key].label)];
          })
        };
        wrapper.appendChild(
          buildField(variantField, row[section.variantKey], function (value) {
            const defaults = JSON.parse(JSON.stringify(variants[value].defaults || {}));
            Object.keys(row).forEach(function (key) {
              delete row[key];
            });
            row[section.variantKey] = value;
            Object.keys(defaults).forEach(function (key) {
              row[key] = defaults[key];
            });
            notify();
            render();
          })
        );
      }

      fields.forEach(function (field) {
        wrapper.appendChild(
          buildField(field, row[field.key], function (value) {
            row[field.key] = value;
            notify();
          })
        );
      });

      wrapper.appendChild(rowTools(section, row, index));
      return wrapper;
    }

    function buildSection(section) {
      const card = document.createElement("section");
      card.className = "table-section";

      const head = document.createElement("div");
      head.className = "table-section-head";
      const title = document.createElement("h3");
      title.textContent = tr(section.title);
      head.appendChild(title);

      const add = document.createElement("button");
      add.type = "button";
      add.className = "button";
      add.textContent = tr(section.addLabel || "Ajouter");
      add.addEventListener("click", function () {
        const rows = data.rows[section.key];
        if (section.variantKey) {
          const variantKey = section.defaults[section.variantKey];
          const row = JSON.parse(JSON.stringify(section.variants[variantKey].defaults || {}));
          row[section.variantKey] = variantKey;
          rows.push(row);
        } else {
          rows.push(JSON.parse(JSON.stringify(section.defaults || {})));
        }
        notify();
        render();
      });
      head.appendChild(add);
      card.appendChild(head);

      const rows = data.rows[section.key] || [];
      if (!rows.length) {
        const empty = document.createElement("p");
        empty.className = "empty";
        empty.textContent = tr("Aucun élément pour l'instant.");
        card.appendChild(empty);
      }
      rows.forEach(function (row, index) {
        card.appendChild(buildRow(section, row, index));
      });
      return card;
    }

    function buildHeader() {
      const fields = config.header || [];
      if (!fields.length) {
        return null;
      }
      const card = document.createElement("section");
      card.className = "table-section";
      const head = document.createElement("div");
      head.className = "table-section-head";
      const title = document.createElement("h3");
      title.textContent = tr("Réglages");
      head.appendChild(title);
      card.appendChild(head);

      const grid = document.createElement("div");
      grid.className = "header-grid";
      fields.forEach(function (field) {
        grid.appendChild(
          buildField(field, data.header[field.key], function (value) {
            data.header[field.key] = value;
            notify();
          })
        );
      });
      card.appendChild(grid);
      return card;
    }

    function render() {
      host.replaceChildren();
      const header = buildHeader();
      if (header) {
        host.appendChild(header);
      }
      config.sections.forEach(function (section) {
        host.appendChild(buildSection(section));
      });
    }

    return {
      load: function (nextConfig, nextData) {
        config = nextConfig;
        data = nextData;
        render();
      },
      getData: function () {
        return data;
      },
      refresh: function () {
        if (config && data) {
          render();
        }
      }
    };
  }

  namespace.buildField = buildField;
  namespace.initialData = initialData;
  namespace.createTableEditor = create;
})(window.MermaidEditor);
