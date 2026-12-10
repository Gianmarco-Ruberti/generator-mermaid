// Éditeur graphique : nœuds déplaçables et liens tracés à la souris.
// Les positions restent locales au navigateur : elles n'ont pas de sens dans
// le code Mermaid, qui décide seul de la mise en page.
window.MermaidEditor = window.MermaidEditor || {};

(function (namespace) {
  "use strict";

  const SVG_NS = "http://www.w3.org/2000/svg";
  const MAX_WIDTH = 230;
  const MIN_WIDTH = 110;
  const LINE_HEIGHT = 17;

  function element(name, attributes) {
    const node = document.createElementNS(SVG_NS, name);
    if (attributes) {
      Object.keys(attributes).forEach(function (key) {
        node.setAttribute(key, attributes[key]);
      });
    }
    return node;
  }

  /** Découpe un libellé en lignes courtes pour tenir dans un nœud. */
  function wrapLabel(text, maxChars) {
    const words = String(text || "").split(/\s+/).filter(Boolean);
    const lines = [];
    let current = "";
    words.forEach(function (word) {
      const candidate = current ? current + " " + word : word;
      if (candidate.length > maxChars && current) {
        lines.push(current);
        current = word;
      } else {
        current = candidate;
      }
    });
    if (current) {
      lines.push(current);
    }
    if (!lines.length) {
      lines.push("");
    }
    return lines.slice(0, 4);
  }

  const tr = function (text) {
    return namespace.t ? namespace.t(text) : text;
  };

  function create(host, options) {
    const callbacks = options || {};
    const svg = element("svg", { xmlns: SVG_NS });
    const defs = element("defs");
    const marker = element("marker", {
      id: "graph-arrow",
      viewBox: "0 0 10 10",
      refX: 9,
      refY: 5,
      markerWidth: 7,
      markerHeight: 7,
      orient: "auto-start-reverse"
    });
    marker.appendChild(element("path", { d: "M 0 0 L 10 5 L 0 10 Z", fill: "#9aa4bb" }));
    defs.appendChild(marker);
    const layer = element("g");
    svg.appendChild(defs);
    svg.appendChild(layer);
    host.appendChild(svg);

    const state = {
      config: null,
      direction: "TD",
      nodes: [],
      edges: [],
      positions: {},
      selection: null
    };

    let drag = null;
    let linking = null;

    function canvasPoint(event) {
      const bounds = svg.getBoundingClientRect();
      return { x: event.clientX - bounds.left, y: event.clientY - bounds.top };
    }

    function positionOf(node) {
      return state.positions[node.id] || { x: 120, y: 90 };
    }

    function nodeGeometry(node) {
      const lines = wrapLabel(node.label, 20);
      const longest = lines.reduce(function (max, line) {
        return Math.max(max, line.length);
      }, 0);
      const width = Math.max(MIN_WIDTH, Math.min(MAX_WIDTH, longest * 7.4 + 34));
      const height = Math.max(52, lines.length * LINE_HEIGHT + 22);
      return { lines: lines, width: width, height: height };
    }

    function shapeElement(node, width, height) {
      const extra = node.extra || {};
      const shape = extra.shape || "round";
      const half = { x: width / 2, y: height / 2 };
      switch (shape) {
        case "rectangle":
          return element("rect", { x: -half.x, y: -half.y, width: width, height: height, rx: 6 });
        case "stadium":
          return element("rect", { x: -half.x, y: -half.y, width: width, height: height, rx: half.y });
        case "circle":
          return element("ellipse", { cx: 0, cy: 0, rx: half.x, ry: half.y });
        case "rhombus":
          return element("polygon", {
            points: "0," + -half.y + " " + half.x + ",0 0," + half.y + " " + -half.x + ",0"
          });
        case "hexagon":
          return element("polygon", {
            points:
              -half.x + ",0 " + (-half.x / 2) + "," + -half.y + " " + half.x / 2 + "," + -half.y + " " +
              half.x + ",0 " + half.x / 2 + "," + half.y + " " + (-half.x / 2) + "," + half.y
          });
        case "parallelogram":
          return element("polygon", {
            points:
              (-half.x + 16) + "," + -half.y + " " + half.x + "," + -half.y + " " +
              (half.x - 16) + "," + half.y + " " + -half.x + "," + half.y
          });
        case "trapezoid":
          return element("polygon", {
            points:
              (-half.x + 18) + "," + -half.y + " " + (half.x - 18) + "," + -half.y + " " +
              half.x + "," + half.y + " " + -half.x + "," + half.y
          });
        default:
          return element("rect", { x: -half.x, y: -half.y, width: width, height: height, rx: 12 });
      }
    }

    function edgeKey(index) {
      return String(index);
    }

    function drawEdge(edge, index) {
      const from = positionOf(resolveNode(edge.from));
      const to = positionOf(resolveNode(edge.to));
      const selected =
        state.selection && state.selection.kind === "edge" && state.selection.id === edgeKey(index);
      const group = element("g", { class: "edge" + (selected ? " is-selected" : "") });
      const path = element("path", {
        class: "edge-path",
        d: linkPath(from, to),
        "marker-end": "url(#graph-arrow)"
      });
      group.appendChild(path);
      const hit = element("path", { class: "edge-hit", d: linkPath(from, to) });
      hit.addEventListener("pointerdown", function (event) {
        event.stopPropagation();
        select({ kind: "edge", id: edgeKey(index) });
      });
      group.appendChild(hit);
      const label = String(edge.label || "").trim();
      if (label) {
        const text = element("text", {
          class: "edge-label",
          x: (from.x + to.x) / 2,
          y: (from.y + to.y) / 2 - 7
        });
        text.textContent = label;
        group.appendChild(text);
      }
      layer.appendChild(group);
    }

    function linkPath(from, to) {
      const deltaX = to.x - from.x;
      const deltaY = to.y - from.y;
      const distance = Math.hypot(deltaX, deltaY) || 1;
      const unitX = deltaX / distance;
      const unitY = deltaY / distance;
      const start = { x: from.x + unitX * 26, y: from.y + unitY * 26 };
      const end = { x: to.x - unitX * 30, y: to.y - unitY * 30 };
      return "M " + start.x + " " + start.y + " L " + end.x + " " + end.y;
    }

    function resolveNode(id) {
      for (let index = 0; index < state.nodes.length; index += 1) {
        if (state.nodes[index].id === id) {
          return state.nodes[index];
        }
      }
      return { id: id, label: "" };
    }

    function drawNode(node) {
      const geometry = nodeGeometry(node);
      const position = positionOf(node);
      const selected =
        state.selection && state.selection.kind === "node" && state.selection.id === node.id;
      const group = element("g", {
        class: "node" + (selected ? " is-selected" : ""),
        transform: "translate(" + position.x + " " + position.y + ")"
      });
      group.appendChild(shapeElement(node, geometry.width, geometry.height));
      geometry.lines.forEach(function (line, index) {
        const text = element("text", {
          x: 0,
          y: (index - (geometry.lines.length - 1) / 2) * LINE_HEIGHT
        });
        text.textContent = line;
        group.appendChild(text);
      });

      const handle = element("circle", {
        class: "handle",
        cx: geometry.width / 2 + 9,
        cy: 0,
        r: 6
      });
      handle.addEventListener("pointerdown", function (event) {
        event.stopPropagation();
        const point = canvasPoint(event);
        linking = { from: node.id, x: point.x, y: point.y };
        svg.setPointerCapture(event.pointerId);
        draw();
      });
      group.appendChild(handle);

      group.addEventListener("pointerdown", function (event) {
        event.stopPropagation();
        select({ kind: "node", id: node.id });
        const point = canvasPoint(event);
        drag = {
          id: node.id,
          dx: position.x - point.x,
          dy: position.y - point.y
        };
        svg.setPointerCapture(event.pointerId);
      });

      layer.appendChild(group);
    }

    function draw() {
      layer.replaceChildren();
      state.edges.forEach(drawEdge);
      if (linking) {
        const origin = positionOf(resolveNode(linking.from));
        layer.appendChild(
          element("line", {
            class: "temp-link",
            x1: origin.x,
            y1: origin.y,
            x2: linking.x,
            y2: linking.y
          })
        );
      }
      state.nodes.forEach(drawNode);
    }

    function nodeAt(point) {
      for (let index = state.nodes.length - 1; index >= 0; index -= 1) {
        const node = state.nodes[index];
        const geometry = nodeGeometry(node);
        const position = positionOf(node);
        if (
          Math.abs(point.x - position.x) <= geometry.width / 2 + 6 &&
          Math.abs(point.y - position.y) <= geometry.height / 2 + 6
        ) {
          return node;
        }
      }
      return null;
    }

    function select(selection) {
      state.selection = selection;
      draw();
      if (callbacks.onSelect) {
        callbacks.onSelect(selection);
      }
    }

    function changed() {
      if (callbacks.onChange) {
        callbacks.onChange();
      }
    }

    function findRoot() {
      const children = {};
      state.edges.forEach(function (edge) {
        children[edge.to] = true;
      });
      for (let index = 0; index < state.nodes.length; index += 1) {
        if (!children[state.nodes[index].id]) {
          return state.nodes[index];
        }
      }
      return null;
    }

    /** Replace les nœuds sur une grille, ou en arbre pour une carte mentale. */
    function layout() {
      if (state.config && state.config.mindmap) {
        layoutTree();
        return;
      }
      const columns = Math.max(1, Math.ceil(Math.sqrt(state.nodes.length)));
      state.nodes.forEach(function (node, index) {
        if (state.positions[node.id]) {
          return;
        }
        state.positions[node.id] = {
          x: 125 + (index % columns) * 215,
          y: 85 + Math.floor(index / columns) * 125
        };
      });
    }

    function layoutTree() {
      const parentOf = {};
      state.edges.forEach(function (edge) {
        if (!parentOf[edge.to]) {
          parentOf[edge.to] = edge.from;
        }
      });
      const children = {};
      state.nodes.forEach(function (node) {
        children[node.id] = [];
      });
      let root = null;
      state.nodes.forEach(function (node) {
        const parent = parentOf[node.id];
        if (parent && children[parent]) {
          children[parent].push(node);
        } else if (!root) {
          root = node;
        }
      });

      const positions = {};
      let row = 0;
      const visited = {};
      const visit = function (node, depth) {
        if (visited[node.id]) {
          return;
        }
        visited[node.id] = true;
        positions[node.id] = { x: 130 + depth * 215, y: 75 + row * 92 };
        row += 1;
        children[node.id].forEach(function (child) {
          visit(child, depth + 1);
        });
      };
      if (root) {
        visit(root, 0);
      }
      state.nodes.forEach(function (node) {
        if (!positions[node.id]) {
          positions[node.id] = { x: 130, y: 75 + row * 92 };
          row += 1;
        }
      });
      state.positions = positions;
    }

    function connect(source, target) {
      const config = state.config || {};
      if (config.mindmap) {
        // Une idée n'a qu'un parent : le nouveau lien remplace l'ancien.
        state.edges = state.edges.filter(function (edge) {
          return edge.to !== target;
        });
      }
      const exists = state.edges.some(function (edge) {
        return edge.from === source && edge.to === target;
      });
      if (!exists) {
        state.edges.push({ from: source, to: target, label: "", extra: {} });
        if (config.mindmap) {
          layoutTree();
        }
        changed();
      }
      draw();
    }

    svg.addEventListener("pointermove", function (event) {
      const point = canvasPoint(event);
      if (drag) {
        state.positions[drag.id] = { x: point.x + drag.dx, y: point.y + drag.dy };
        draw();
      } else if (linking) {
        linking.x = point.x;
        linking.y = point.y;
        draw();
      }
    });

    svg.addEventListener("pointerup", function (event) {
      if (linking) {
        const target = nodeAt(canvasPoint(event));
        const source = linking.from;
        linking = null;
        if (target && target.id !== source) {
          connect(source, target.id);
        } else {
          draw();
        }
      }
      drag = null;
    });

    svg.addEventListener("pointerdown", function () {
      select(null);
    });

    svg.addEventListener("dblclick", function (event) {
      const point = canvasPoint(event);
      if (!nodeAt(point)) {
        addNode(point);
      }
    });

    function nextId() {
      let counter = state.nodes.length + 1;
      let candidate = "n" + counter;
      const used = {};
      state.nodes.forEach(function (node) {
        used[node.id] = true;
      });
      while (used[candidate]) {
        counter += 1;
        candidate = "n" + counter;
      }
      return candidate;
    }

    function addNode(point) {
      const id = nextId();
      state.nodes.push({ id: id, label: tr("Nœud") + " " + (state.nodes.length + 1), extra: {} });
      const bounds = host.getBoundingClientRect();
      state.positions[id] = point || {
        x: Math.max(120, bounds.width / 2) + (state.nodes.length % 4) * 12,
        y: Math.max(90, bounds.height / 3) + (state.nodes.length % 4) * 10
      };
      if (state.config && state.config.mindmap) {
        const root = findRoot();
        if (root) {
          state.edges.push({ from: root.id, to: id, label: "", extra: {} });
        }
      }
      layout();
      select({ kind: "node", id: id });
      changed();
    }

    function deleteSelection() {
      const selection = state.selection;
      if (!selection) {
        return;
      }
      if (selection.kind === "node") {
        state.nodes = state.nodes.filter(function (node) {
          return node.id !== selection.id;
        });
        state.edges = state.edges.filter(function (edge) {
          return edge.from !== selection.id && edge.to !== selection.id;
        });
        delete state.positions[selection.id];
      } else {
        state.edges.splice(Number(selection.id), 1);
      }
      state.selection = null;
      layout();
      draw();
      if (callbacks.onSelect) {
        callbacks.onSelect(null);
      }
      changed();
    }

    function selectedNode() {
      if (!state.selection || state.selection.kind !== "node") {
        return null;
      }
      const id = state.selection.id;
      const found = state.nodes.filter(function (node) {
        return node.id === id;
      });
      return found.length ? found[0] : null;
    }

    function selectedEdge() {
      if (!state.selection || state.selection.kind !== "edge") {
        return null;
      }
      return state.edges[Number(state.selection.id)] || null;
    }

    function load(config, model) {
      state.config = config;
      state.direction = model.direction || "TD";
      state.nodes = JSON.parse(JSON.stringify(model.nodes || []));
      state.edges = JSON.parse(JSON.stringify(model.edges || []));
      state.positions = {};
      Object.keys(model.positions || {}).forEach(function (id) {
        state.positions[id] = {
          x: model.positions[id].x,
          y: model.positions[id].y
        };
      });
      state.selection = null;
      layout();
      draw();
      if (callbacks.onSelect) {
        callbacks.onSelect(null);
      }
    }

    function snapshot() {
      return {
        direction: state.direction,
        nodes: JSON.parse(JSON.stringify(state.nodes)),
        edges: JSON.parse(JSON.stringify(state.edges)),
        positions: JSON.parse(JSON.stringify(state.positions))
      };
    }

    return {
      load: load,
      getModel: snapshot,
      getSelection: function () {
        return state.selection;
      },
      getSelectedNode: selectedNode,
      getSelectedEdge: selectedEdge,
      addNode: function () {
        addNode(null);
      },
      deleteSelection: deleteSelection,
      setDirection: function (direction) {
        state.direction = direction;
        changed();
      },
      updateLabel: function (value) {
        const node = selectedNode();
        if (node) {
          node.label = value;
          draw();
          changed();
          return;
        }
        const edge = selectedEdge();
        if (edge) {
          edge.label = value;
          draw();
          changed();
        }
      },
      updateExtra: function (key, value) {
        const target = selectedNode() || selectedEdge();
        if (!target) {
          return;
        }
        target.extra = target.extra || {};
        target.extra[key] = value;
        if (key === "kind" && state.config && state.config.mindmap) {
          layoutTree();
        }
        draw();
        changed();
      }
    };
  }

  namespace.createGraphEditor = create;
})(window.MermaidEditor);
