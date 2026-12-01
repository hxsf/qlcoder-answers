---
id: 34
hexid: '7581'
title: 喜刷刷
source: https://qlcoder.app/task/7581
archived_on: '2026-12-01'
availability: 开放
solution_status: 未解决
prerequisites:
- 4
points: 76.92
scoring: 题页显示积分
author:
  name: 若远
  avatar: ../assets/avatars/missing.png
  avatar_url: https://qlcoder.app/avatars/thumb/missing.png
  role: 阿里巴巴 淘海外 移动事业部 反作弊专家
  location: 浙江省|杭州
  note: 虚假信息不仅占用了大量的服务器资源,还非常影响用户体验。 只有完全了解刷单公司是怎么操作的...才能彻底的防御住虚假信息的攻击...
  avatar_type: 站点默认头像
statement_source: 现站题面
---

# 喜刷刷

## 题面

现在的互联网上充斥着非常大量的虚假信息，比如——

- 微博僵尸粉
- 淘宝刷单
- [知乎刷赞](http://www.zhihu.com/question/26802350)
- [垃圾邮件](http://baike.baidu.com/view/1522.htm)

任何一个ugc性质的网站都需要做好一个基本功：识别哪些是真实用户沉淀的内容，哪些是程序模拟真实用户产生的恶意行为。 一般各个公司都会有一个专门的小分队：anti-spam team。 @若远同学就是专业防刷30年…

这里有一个[最帅coder评选排行榜](https://qlcoder.app/train/handsomerank)…

用户可以上传他认为最帅的coder的**名字**及其**头像**，并为他点赞…

被点赞数超过1000的coder，通过此题…

---

一般点赞这种行为会设计一个验证码…来区别您是普通人还是机器…

我们网站是coder专享的…验证码当然会难一点啦~
这里的验证码是一个自然数x…他能使 md5(当天日期+你的用户名+当前的票数+x)的前6位都是0…

举例: 假如2015年12月4号食年已经拿到了1014票,当你想投第1015票的时候,你的验证码可以是12011618,因为
"20151204shinian101412011618"的md5值是"0000003A19CF73CF3E9799219A9FFF4F",这个md5前6位都是0…

```
<?php
$date="20151204";//日期
$name="shinian";//你支持的帅coder的用户名(大多数情况就是你自己)
$vote=1014;//当前的票数
$str=$date.$name.$vote;//php中的.代表字符串拼接
for($checkcode=0;;$checkcode++)
{

$ans=md5($str.$checkcode);
if(strpos($ans,"000000")===0)
{   
echo($checkcode."\n");
break;
}   
}
?>
```

当你的票数超过1000，再次投票即可看见答案

## 题解与验证

这道互动题讨论社区投票中的防刷机制。站点将投票与一道计算题以及当前账号的投票状态关联，满足条件后才显示答案。

仓库保留了旧站时期的 PHP 记录。题面没有可在本地独立验算的固定答案，本次未发起投票。
