// Construction de la charge utile JSON envoyée à /api/code.
// Isolé de l'interface pour rester testable hors navigateur.
window.MermaidEditor = window.MermaidEditor || {};

(function (namespace) {
  "use strict";

  function setPath(target, path, value) {
    const parts = path.split(".");
    let cursor = target;
    for (let index = 0; index < parts.length - 1; index += 1) {
      const key = parts[index];
      if (typeof cursor[key] !== "object" || cursor[key] === null) {
        cursor[key] = {};
      }
      cursor = cursor[key];
    }
    cursor[parts[parts.length - 1]] = value;
  }

  function splitLines(value) {
    if (!value) {
      return [];
    }
    return String(value)
      .split("\n")
      .map(function (line) {
        return line.trim();
      })
      .filter(function (line) {
        return line !== "";
      });
  }

  function rowRecord(section, row) {
    const record = {};
    if (section.variantKey) {
      record.kind = row[section.variantKey];
      const variant = section.variants[row[section.variantKey]];
      (variant ? variant.fields : []).forEach(function (field) {
        record[field.key] = row[field.key];
      });
      return record;
    }
    section.fields.forEach(function (field) {
      record[field.key] = row[field.key];
    });
    return record;
  }

  function buildTablePayload(type, data) {
    const config = namespace.types[type];
    const payload = { kind: type };
    (config.header || []).forEach(function (field) {
      setPath(payload, field.key, data.header[field.key]);
    });
    config.sections.forEach(function (section) {
      payload[section.key] = (data.rows[section.key] || []).map(function (row) {
        return rowRecord(section, row);
      });
    });
    return payload;
  }

  function resolveName(nodes, id) {
    for (let index = 0; index < nodes.length; index += 1) {
      if (nodes[index].id === id) {
        return String(nodes[index].label || id).trim() || id;
      }
    }
    return id;
  }

  function parentOf(edges, id) {
    for (let index = 0; index < edges.length; index += 1) {
      if (edges[index].to === id) {
        return edges[index].from;
      }
    }
    return null;
  }

  function buildGraphPayload(type, model) {
    const nodes = model.nodes || [];
    const edges = model.edges || [];
    const direction = model.direction || "TD";

    switch (type) {
      case "state":
        return {
          kind: "state",
          direction: direction,
          nodes: nodes.map(function (node) {
            const kind = (node.extra && node.extra.kind) || "normal";
            return {
              id: node.id,
              label: kind === "normal" ? node.label : null,
              kind: kind
            };
          }),
          edges: edges.map(function (edge) {
            return { from: edge.from, to: edge.to, label: edge.label || null };
          })
        };
      case "class":
        return {
          kind: "class",
          direction: direction,
          classes: nodes.map(function (node) {
            return {
              id: String(node.label || node.id).trim() || node.id,
              name: null,
              members: splitLines(node.extra && node.extra.members)
            };
          }),
          relations: edges.map(function (edge) {
            const extra = edge.extra || {};
            return {
              from: resolveName(nodes, edge.from),
              to: resolveName(nodes, edge.to),
              kind: extra.kind || "association",
              label: edge.label || null,
              from_cardinality: extra.from_cardinality || null,
              to_cardinality: extra.to_cardinality || null
            };
          })
        };
      case "er":
        return {
          kind: "er",
          entities: nodes.map(function (node) {
            return {
              id: String(node.label || node.id).trim() || node.id,
              attributes: splitLines(node.extra && node.extra.attributes)
            };
          }),
          relations: edges.map(function (edge) {
            const extra = edge.extra || {};
            return {
              from: resolveName(nodes, edge.from),
              to: resolveName(nodes, edge.to),
              from_side: extra.from_side || "one",
              to_side: extra.to_side || "one",
              label: edge.label || null,
              identifying: Boolean(extra.identifying)
            };
          })
        };
      case "mindmap":
        return {
          kind: "mindmap",
          nodes: nodes.map(function (node) {
            return {
              id: node.id,
              label: node.label,
              parent: parentOf(edges, node.id)
            };
          })
        };
      default:
        return {
          kind: "flowchart",
          direction: direction,
          nodes: nodes.map(function (node) {
            return {
              id: node.id,
              label: node.label,
              shape: (node.extra && node.extra.shape) || "rectangle"
            };
          }),
          edges: edges.map(function (edge) {
            return {
              from: edge.from,
              to: edge.to,
              label: edge.label || null,
              style: (edge.extra && edge.extra.style) || "arrow"
            };
          })
        };
    }
  }

  /**
   * Construit la requête pour un type donné.
   * `source` contient soit `graph` (modèle du plan), soit `table` (données des formulaires).
   */
  function buildPayload(type, source) {
    const config = namespace.types[type];
    if (config.mode === "graph") {
      return buildGraphPayload(type, source.graph || {});
    }
    return buildTablePayload(type, source.table);
  }

  namespace.buildPayload = buildPayload;
})(window.MermaidEditor);
