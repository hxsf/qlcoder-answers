---
id: 145
hexid: 76ce
title: Sass
source: https://qlcoder.app/task/76ce
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 144
points: 66.67
scoring: 题页显示积分
author:
  name: shinian
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 千里码 网站开发
  location: 浙江省|杭州
  note: 如果一种语言很烂然而又不得不用它的时候，发明另一种更好的语言来生成烂语言的代码……
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# Sass

## 题面

CSS是一组用于排版的命令，面向的用户是设计师。所以从编程的角度来看，CSS缺乏很多实用的功能，比如变量、继承、条件判断等。

于是就出现了一些改良方案，这些改良方案大体上来说是创造另一种功能丰富的新语言，这种新语言编译后生成对应的CSS代码。所以类似的改良方案也被称作CSS预处理器。

而Sass是一种比较流行的CSS预处理器，功能丰富，语法友好，推荐大家用Sass代替日常的CSS编写开发。如果还不知道Sass的话，科普大师阮一峰有一篇非常不错的[Sass入门介绍](http://www.ruanyifeng.com/blog/2012/06/sass.html)，看完就有一个初步的认识了。

现在这里有一个[示例网页](question/connect-three-demo.html)，里面实现了一个简单功能：

- 对格子点击，格子的内容会在点和圈之间切换
- 如果有任意三个格子内容是圈，下方p标签的内容为`connected`
- 否则下方p标签的内容为`not_connected`

现在要你提交一段**Sass代码**使得：

- 如果存在任意一个x\*y(x>=3, y>=3)的矩形区域，该区域满足：

  - 最外面的一圈（矩形的边）全部是圆圈
  - 矩形内部的格子全部是点
- 那么下方p标签的内容为`connected`
- 否则下方p标签的内容为`not_connected`

举例：

`connected`，最小的满足条件的矩形：

```
○○○
○·○
○○○
```

`connected`，虽然周围多了些无用的圆圈，但还是存在一个3\*3满足条件的矩形：

```
○○○○
○○·○
○○○○
○○○○
```

`connected`，有两个符合条件的矩形：

```
○○○○○○
○·○○·○
○○○○○○
```

`not_connected`，右下角的矩形不满足最外围（矩形的边）都是圆圈的条件：

```
○○○
○··
○··
```

`not_connected`，中间有一个圆圈，不满足矩形内部必须全部为点的条件：

```
○○○○○
○···○
○·○·○
○···○
○○○○○
```

提交的Sass代码会在后台以Sass语法（非SCSS语法，也就是没有花括号的语法）编译（Sass版本：`Sass 3.4.22 (Selective Steve)`）成CSS，以`<link>`的形式引入。

例如，提交Sass代码：

```
$check: "input:checked"
#{$check} ~ #{$check} ~ #{$check} ~ p:after
  content: "connected"
```

就实现了示例网页的功能。

后台用Selenium控制FireFox(具体版本为:`Mozilla Firefox 45.3.0`)进行测试，测试大概需要10s~30s（取决于你提交的CSS的复杂程度）。

由于测试一次速度较慢，推荐本地调试好，确认无误后才提交。

为了确保大家理解了Sass，能用Sass简化CSS的编写，所以本题要求提交的代码长度不得超过1000。

为了避免有人写Sass死循环，Sass编译时间最长10秒。

提示：先思考用CSS怎么实现这个功能，再用Sass来简化CSS。

提交后排队评测，一般二十秒左右出结果。编译用的是题面写的 Sass 3.4.22，编译时有任何输出（包括警告）都算编译错误；页面用无头 Chromium 检查（题面里说的 Firefox 45 是原站的）。想在本机跑：编译出的 CSS 用 `<link>` 引进题面的示例网页，把 [connect-check.js](question/connect-check.js) 最后一行的 `'three'` 改成 `'rect'`，整段粘进浏览器的控制台（F12）。

## 题解与验证

在 7×7 棋盘中寻找宽、高至少为 3 的空心矩形。矩形边缘须全部选中，内部须全部未选。提交的是不超过 1000 字节的缩进式 Sass。[新站题面](https://qlcoder.app/task/76ce)

`solution.sass` 枚举 3 至 7 的宽高，用相邻兄弟选择器拼出所需边缘和内部状态，并跳过每行剩余元素。规则命中时更改后续段落的生成内容。文件为 525 字节。

以下命令在本目录运行，使用 macOS 自带的 Ruby 2.6（`/usr/bin/ruby`）、RubyGems 和 curl。其他环境可替换为兼容的 Ruby 2.x 和相应的 `gem` 路径。首次运行时将题面指定的 Sass 3.4.22 解包到本题的 `.cache/`。已有缓存时可跳过此步。

```sh
mkdir -p .cache
curl -fL --retry 2 https://rubygems.org/downloads/sass-3.4.22.gem -o .cache/sass-3.4.22.gem
/usr/bin/gem unpack .cache/sass-3.4.22.gem --target .cache
```

用 Ruby 直接运行此版本的编译器，生成答案样式表。

```sh
/usr/bin/ruby -I .cache/sass-3.4.22/lib .cache/sass-3.4.22/bin/sass --no-cache --sourcemap=none solution.sass solution.css
```

复验时复制 `question/connect-three-demo.html`，删除两条提交区域注释之间的示例规则，在 `<head>` 中引入编译后的 CSS。打开这一副本，将 `question/connect-check.js` 最后一行的 `'three'` 改为 `'rect'` 后在浏览器控制台运行。本地使用 Sass 3.4.22 编译，Chromium 自测和新站评测均通过全部 5,702 个盘面。

历史演示 `index.html` 使用 `.item.active` 样式类。用同一份编译器生成 CSS 和源映射后可打开该页面。`css/style_old.css` 另存着一份直接使用 `input:checked` 的旧答案。

```sh
/usr/bin/ruby -I .cache/sass-3.4.22/lib .cache/sass-3.4.22/bin/sass --no-cache sass/style.sass css/style.css
```
