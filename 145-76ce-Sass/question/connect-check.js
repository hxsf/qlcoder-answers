// 144、145 号题的检查脚本（按题面规则重写，不是原站的评测程序）。线上评测用的就是这一份。
// 本地用法：浏览器打开改好的示例页，F12 → Console，粘贴整段回车。
//           最后一行 'three' 是 144（三子相连），改成 'rect' 是 145（空心矩形）。
(function (mode) {
  var N = 7, boxes = [].slice.call(document.querySelectorAll('input[type=checkbox]')), p = document.querySelector('p');
  var at = function (g, y, x) { return y >= 0 && y < N && x >= 0 && x < N && g[y * N + x]; };
  function three(g) {                       // 横、竖、两个斜向，有没有三个圈连着
    var d = [[0, 1], [1, 0], [1, 1], [1, -1]];
    for (var y = 0; y < N; y++) for (var x = 0; x < N; x++) for (var k = 0; k < 4; k++)
      if (at(g, y, x) && at(g, y + d[k][0], x + d[k][1]) && at(g, y + 2 * d[k][0], x + 2 * d[k][1])) return true;
    return false;
  }
  function rects(f) {                       // 枚举所有长宽都不小于 3 的矩形
    for (var t = 0; t < N; t++) for (var l = 0; l < N; l++) for (var b = t + 2; b < N; b++) for (var r = l + 2; r < N; r++) f(t, l, b, r);
  }
  function rect(g) {                        // 有没有一圈全是圈、里面全是点的矩形
    var hit = false;
    rects(function (t, l, b, r) {
      for (var y = t; y <= b; y++) for (var x = l; x <= r; x++)
        if (!!g[y * N + x] !== (y === t || y === b || x === l || x === r)) return;
      hit = true;
    });
    return hit;
  }
  var rnd = function (n) { return Math.floor(Math.random() * n); };
  var empty = function () { return boxes.map(function () { return false; }); };
  var random = function (dens) { return boxes.map(function () { return Math.random() < dens; }); };
  var flip = function (g) { var h = g.slice(), i = rnd(h.length); h[i] = !h[i]; return h; };
  var stamp = function (g, t, l, b, r) {    // 在盘面上画一个空心矩形
    for (var y = t; y <= b; y++) for (var x = l; x <= r; x++) g[y * N + x] = (y === t || y === b || x === l || x === r);
    return g;
  };
  var want = mode === 'rect' ? rect : three;
  var cases = [empty(), boxes.map(function () { return true; })];
  if (mode === 'rect') {
    rects(function (t, l, b, r) {           // 每个矩形单独画一遍，再各翻一两格；再画在随机的盘面上
      var g = stamp(empty(), t, l, b, r);
      cases.push(g, flip(g), flip(g), flip(flip(g)));
      for (var k = 0; k < 4; k++) { var h = stamp(random([0.2, 0.5, 0.8][k % 3]), t, l, b, r); cases.push(h, flip(h)); }
    });
  } else {
    for (var i = 0; i < N * N - 2; i++) for (var s = 1; s <= N + 1; s++) {   // 页面顺序上等距的三格：含真三连，也含跨行的假三连
      var g = empty(); if (i + 2 * s >= N * N) continue;
      g[i] = g[i + s] = g[i + 2 * s] = true; cases.push(g, flip(g));
    }
    for (var m = 0; m < 600; m++) {         // 尽量多放圈又不成三连的盘面，再多放一个（多半就成了）
      var g2 = empty(), order = boxes.map(function (_, j) { return j; }).sort(function () { return Math.random() - 0.5; });
      order.forEach(function (j) { g2[j] = true; if (three(g2)) g2[j] = false; });
      var h2 = g2.slice(), offs = order.filter(function (j) { return !g2[j]; });
      if (offs.length) h2[offs[rnd(offs.length)]] = true;
      cases.push(g2, h2);
    }
  }
  for (var n = 0; n < 3000; n++) cases.push(random([0.15, 0.3, 0.5, 0.7, 0.85, 0.95][n % 6]));   // 随机盘面，疏密都有
  var bad = 0, pos = 0, first = '';
  var draw = function (g) { return g.map(function (v) { return v ? '○' : '·'; }).join('').match(/.{7}/g).join('\n'); };
  cases.forEach(function (g) {
    boxes.forEach(function (b, j) { b.checked = g[j]; });
    var exp = want(g) ? 'connected' : 'not_connected'; if (exp === 'connected') pos++;
    var got = getComputedStyle(p, '::after').content.replace(/^["']|["']$/g, '');
    if (got !== exp && !bad++) first = '第一处不对：应该是 ' + exp + '，页面是 ' + got.slice(0, 40) + '\n' + draw(g);
  });
  boxes.forEach(function (b) { b.checked = false; });
  var msg = bad ? '不通过：' + cases.length + ' 个盘面里有 ' + bad + ' 个不对。\n' + first
                : '通过：' + cases.length + ' 个盘面都对（其中 ' + pos + ' 个应该是 connected）';
  console.log(msg); return msg;
})('three');
