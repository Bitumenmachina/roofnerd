/* The made-up house, to turn and tap. Needs THREE (r147), THREE.GLTFLoader, THREE.OrbitControls. */
(function () {
  var box = document.getElementById('house');
  var said = document.getElementById('house-said');
  var note = document.getElementById('house-note');
  if (!box || !window.THREE || !THREE.GLTFLoader || !THREE.OrbitControls) {
    if (note) note.textContent = 'The 3D view did not load here. The pictures below show the same house.';
    return;
  }
  var css = getComputedStyle(document.documentElement);
  function tok(name, fallback) { var v = css.getPropertyValue(name).trim(); return v || fallback; }

  var renderer;
  try { renderer = new THREE.WebGLRenderer({ antialias: true, alpha: false }); }
  catch (e) { note.textContent = 'This device would not draw the 3D view. The pictures below show the same house.'; return; }
  renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
  renderer.outputEncoding = THREE.sRGBEncoding;
  box.appendChild(renderer.domElement);
  renderer.domElement.setAttribute('aria-label', 'The made-up sample house in 3D. Drag to turn it, pinch or scroll to move in, tap a part to name it.');
  renderer.domElement.setAttribute('role', 'img');

  var scene = new THREE.Scene();
  scene.background = new THREE.Color(tok('--sky', '#dfe7ee'));
  var camera = new THREE.PerspectiveCamera(38, 16 / 10, 0.1, 500);
  scene.add(new THREE.HemisphereLight(0xffffff, 0x8a8574, 0.62));
  var sun = new THREE.DirectionalLight(0xffffff, 0.5);
  sun.position.set(12, 22, 16);
  scene.add(sun);

  var controls = new THREE.OrbitControls(camera, renderer.domElement);
  controls.enableDamping = true;
  controls.dampingFactor = 0.12;
  controls.maxPolarAngle = Math.PI * 0.495;
  controls.addEventListener('change', ask);

  var asked = false;
  function ask() { if (!asked) { asked = true; requestAnimationFrame(draw); } }
  function draw() {
    asked = false;
    if (controls.update()) ask();
    renderer.render(scene, camera);
  }
  function fit() {
    var w = box.clientWidth, h = box.clientHeight;
    if (!w || !h) return;
    renderer.setSize(w, h, false);
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
    ask();
  }
  window.addEventListener('resize', fit);

  /* What each switch shows, by the kind the program wrote on each part. */
  var layers = {
    roof: ['roof planes', 'roofs'],
    walls: ['walls', 'doors', 'windows'],
    floors: ['floors', 'footings'],
    plumbing: ['pipes'],
    hvac: ['ducts', 'pieces of equipment'],
    electrical: ['cables', 'conduits'],
    fixtures: ['fixtures', 'fittings']
  };
  var parts = [];
  var picked = null, pickedWas = null;

  function show(layer, on) {
    var kinds = layers[layer] || [];
    parts.forEach(function (m) { if (kinds.indexOf(m.userData.kindOf) >= 0) m.visible = on; });
    ask();
  }
  Array.prototype.forEach.call(document.querySelectorAll('[data-layer]'), function (b) {
    b.addEventListener('click', function () {
      var on = b.getAttribute('aria-pressed') !== 'true';
      b.setAttribute('aria-pressed', on ? 'true' : 'false');
      show(b.getAttribute('data-layer'), on);
    });
  });

  function built(gltf) {
    var root = gltf.scene;
    root.traverse(function (o) {
      if (!o.isMesh) return;
      var p = o, kind = null, level = null, name = o.name;
      while (p) {
        if (!kind && p.userData && p.userData.kind && p.userData.kind !== 'levels' && p.userData.kind !== 'building') { kind = p.userData.kind; name = p.name || name; }
        if (!level && p.userData && p.userData.kind === 'levels') level = p.name;
        p = p.parent;
      }
      o.userData.kindOf = kind;
      o.userData.said = ((name || 'a part') + (level ? ', ' + level : '')).replace(/_/g, ' ');
      if (kind === 'rooms') { o.visible = false; return; }
      o.material = o.material.clone();
      o.material.side = THREE.DoubleSide;
      if (kind === 'windows') { o.material.transparent = true; o.material.opacity = 0.45; }
      parts.push(o);
    });
    scene.add(root);
    var b = new THREE.Box3().setFromObject(root), c = b.getCenter(new THREE.Vector3()), s = b.getSize(new THREE.Vector3());
    var r = Math.max(s.x, s.y, s.z);
    controls.target.copy(c);
    camera.position.set(c.x + r * 1.2, c.y + r * 0.7, c.z + r * 1.45);
    controls.minDistance = r * 0.15;
    controls.maxDistance = r * 4;
    var ground = new THREE.Mesh(new THREE.CircleGeometry(r * 8, 64), new THREE.MeshLambertMaterial({ color: new THREE.Color(tok('--ground', '#cfc9b8')) }));
    ground.rotation.x = -Math.PI / 2;
    ground.position.set(c.x, b.min.y - 0.02, c.z);
    scene.add(ground);
    note.textContent = 'Drag to turn. Pinch or scroll to move in. Tap a part to name it.';
    fit();
  }
  function failed() { note.textContent = 'The house\u2019s file did not load here. The pictures below show the same house.'; }
  /* The 3D file travels as text beside the page and is read back into its bytes here. */
  fetch('house.txt').then(function (r) { if (!r.ok) throw new Error('not read'); return r.text(); }).then(function (t) {
    var bin = atob(t.trim()), n = bin.length, bytes = new Uint8Array(n);
    for (var i = 0; i < n; i++) bytes[i] = bin.charCodeAt(i);
    new THREE.GLTFLoader().parse(bytes.buffer, '', built, failed);
  }).catch(failed);

  /* A tap (not a drag) names the part under it. */
  var down = null, ray = new THREE.Raycaster(), at = new THREE.Vector2();
  renderer.domElement.addEventListener('pointerdown', function (e) { down = { x: e.clientX, y: e.clientY }; });
  renderer.domElement.addEventListener('pointerup', function (e) {
    if (!down || Math.abs(e.clientX - down.x) + Math.abs(e.clientY - down.y) > 8) { down = null; return; }
    down = null;
    var r = renderer.domElement.getBoundingClientRect();
    at.set(((e.clientX - r.left) / r.width) * 2 - 1, -((e.clientY - r.top) / r.height) * 2 + 1);
    ray.setFromCamera(at, camera);
    var hit = ray.intersectObjects(parts.filter(function (m) { return m.visible; }), false)[0];
    if (picked) { picked.material.emissive.setHex(pickedWas); picked = null; }
    if (hit) {
      picked = hit.object; pickedWas = picked.material.emissive.getHex();
      picked.material.emissive.setHex(0x8a4b00);
      said.textContent = picked.userData.said;
    } else { said.textContent = 'Nothing picked.'; }
    ask();
  });
  fit();
})();
