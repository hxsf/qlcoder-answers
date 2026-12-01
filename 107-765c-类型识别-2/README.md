---
id: 107
hexid: 765c
title: 类型识别-2
source: https://qlcoder.app/task/765c
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 105
points: 62.5
scoring: 题页显示积分
author:
  name: ikarienator
  avatar: ../assets/avatars/avatar-ikarienator.png
  avatar_url: https://qlcoder.app/uploads/avatar-ikarienator.png
  role: Shape Security 软件工程师
  location: 其它|北美洲
  note: 由于我在mtv,晚上8点不能答疑，如果各位有什么问题可以先在学习资料板块留言^_^。
statement_source: 现站题面
---

# 类型识别-2

## 题面

通常来说，编程语言中都会涉及函数的概念。
考虑下面这个函数：

```
int double(int x) {
return x * 2;
}
```

这个函数接受一个int类型的参数，并且返回一个int类型的值。再比如下面这个函数：

```
int min(int a, int b) {
return a < b ? a : b;
}
```

这个函数接受两个int类型的参数，并返回一个int类型的值。我们可以将这个函数的类型记作`(int, int) -> int`。（这个箭头符号是右结合的）。
我们可以将这个函数换一种写法：

```
function<int(int)> minf(int a) {
return [a](int b) { return a < b ? a : b; };
}
```

这里使用了C++11 lambda，我们通过调用minf函数，返回了另一个函数，如果再调用这个函数，就得到了和min一样的结果。但是这时，这个函数的类型就变成了`int -> (int -> int)`。这告诉我们，所有的多元函数（不包括不带参数的过程）都可以写成A -> B的形式。
现在我们来改进之前的语言ik-language。（应大家要求，我们去掉了赋值语句）

ik-language 2.0
这个语言有下面两个语句（粗体代表直接出现在源代码中的文字，斜体代表可被替换成具体源代码的符号）：

![题图](question/145795309917053.jpg)

其中expr可以是：

![题图](question/145795319027217.jpg)

最后，type可以是：

![题图](question/145795327261162.jpg)

给出形式定义如下：
词法分析：

```
* ID ::= [a-zA-Z][a-zA-Z0-9_]*
* TYPE_ID ::= ID
```

语法分析：

```
* Program := (Statement)*
* Statement := TypeDecl | VarDecl
* TypeDecl := type TYPE_ID
* VarDecl := ID := Expression
* Expression := \( ID : TypeSignature ) -> Expression | Expression1
* Expression1 := Expression1 ( ( Expression ) )? | Expression2
* Expression2 := ID | new TYPE_ID | ( Expression )
* TypeSignature := TypeSignature1 -> TypeSignature | TypeSignature1
* TypeSignature1 := TYPE_ID | ( TypeSignature )
```

其中Program是开始符号。

类型系统的规则，先是ik-language 1.0的规则：

1. 从上向下检查。只考虑正确的语句。出错的语句可以认为是注释。
2. 每一个变量和表达式都有类型。
3. 不能重复定义一个变量或者类型。否则后使用那个语句出错。
4. 名称不同的类型，是不同的类型。
5. 在一个类型没有被定义以前，不可以通过新对象表达式引用这个类型。
6. 在一个变量没有被定义以前，不可以通过引用表达式或者赋值语句引用这个变量。（这个规则可以合并到下面作用域的规则里面）
7. 如果有a := expr，那么变量a的类型是表达式expr的类型。
8. 新对象表达式new A的类型是A。
9. 引用表达式a的类型是“最内层作用域中符号a的定义”的类型。

接下来是附加的ik-language 2.0规则：

1. 假设有\id : type ->expr。expr（可能带有对id的引用）必须能够在将id当作type时完成类型检查。假设这种情况下其类型是B，那么\id : type ->expr的类型是type->B。
2. 如果expr1的类型是A->B，并且有调用表达式expr1(expr2)，那么expr2的类型必须是A，并且整个调用表达式的类型将是B。

有关“最内层作用域中符号a的定义”这一术语，涉及“作用域分析”的内容。这里，ik-language 2.0的规则如下：

1. 作用域是一个从“符号”到“定义”的映射。符号是一个名称，而定义是一段代码。
2. 程序的每个部分都属于一个或多个作用域。
3. 作用域“覆盖”程序的某一个连续的区域。如果两个作用域之间，要么一个作用域的覆盖区域完全包含另一个作用域的包含区域；要么两个作用域的覆盖区域不相交（交集为空集）。在这种情况下，所有作用域形成一个有限偏序集，所以对于程序的每个部分，会有它所属的“最内层”的作用域。如果一个作用域A包含另一个作用域B，并且没有任何一个作用域在A和B之间，那么A被称为B的父作用域，B被称为A的子作用域。
4. 程序的一开始有一个空的作用域。
5. 每一个函数\id : type ->expr 包含在一个覆盖区域为整个函数的“本地作用域”。在这个作用域中，符号id的定义是\id: type，这个定义的类型是type；其他的符号的定义为本地作用于的父作用域中该符号的定义；。
6. 对于每个新变量语句id := expr，有一个从这个新变量语句结尾到程序结尾的作用域。这个作用域中，符号id的定义是expr，这个定义的类型是expr的类型；其他的符号的定义为本地作用于的父作用域中该符号的定义。

这里的例子当然是一个简化的例子，因为我们仅仅讨论了变量的作用域。实际上类型也有作用域。本题的数据中，所有的类型定义语句都被放在了最前面，所以类型的作用域是自然的。在这里就省去不加定义。

下面来看几个例子：

```
type A
a := new A
```

这时a的类型是A。

```
type A
a := \(f: A -> A) -> f
```

a的类型是(A->A)->(A->A)。因为f的类型是A -> A，而它返回A -> A。

```
type A
type B
a := \(a : A) -> \(b : B) -> a
```

a的类型是A->B->A。

这里有一个100030行的[ik-language的源代码.txt](question/type.txt)，请问其中多少行是合法的。
