---
id: 86
hexid: 761d
title: 循环&递归-1
source: https://qlcoder.app/task/761d
archived_on: '2026-12-01'
availability: 开放
solution_status: 已解决
prerequisites:
- 74
points: 33.33
scoring: 题页显示积分
author:
  name: 千里码
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: null
  location: null
  note: 这个函数很有名,它的反函数和并查集还有点关系呢
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 循环&递归-1

## 题面

循环和递归在编程中经常会用到。

有人认为:"所有递归都可以改写成循环,并且循环的效率会大于递归"。
可以参考知乎的某个帖子:[所有递归都可以改写成循环吗？](https://www.zhihu.com/question/20418254)。

奥利奥却不这么认为，奥利奥认为递归的表达能力要比循环高很多呢。

下面有一个伪代码写的递归函数。奥利奥认为它很难被改写成循环。这是一个递归无法被改写成循环的比较好的例子。

```
function f(m,n)
{
if(m==0)return n+1;
if(n==0)return f(m-1,1);
return f(m-1,f(m,n-1));
}
```

这题的答案是`f(7,7)`的16进制表达的最后8位。(答案是一个长度为8的16进制数,请用大写)

## 题解与验证

题面给出 Ackermann 递归，要求用八位大写十六进制表示 `A(7,7)` 的低 32 位。

固定前三个层级依次可得 `A(1,n)=n+2`、`A(2,n)=2n+3`、`A(3,n)=2^(n+3)-3`。第四层满足 `A(4,0)=13` 和 `A(4,n+1)+3 = 2^(A(4,n)+3)`。从 `A(4,2)` 起，右侧是可被 `2^32` 整除的二次幂。按递推式逐层展开，`A(7,7)` 也等于某个参数至少为 2 的第四层值，因此低 32 位与 `-3` 相同。

```sh
python3 -c 'print(f"{(-3) % (2**32):08X}")'
```

答案 `FFFFFFFD` 已通过新站验证。[main.cpp](main.cpp) 保存了用显式栈模拟递归的早期实验。执行 `c++ main.cpp -o /tmp/qlcoder-086 && /tmp/qlcoder-086` 可复现其小样例 `A(1,1)=3`。
