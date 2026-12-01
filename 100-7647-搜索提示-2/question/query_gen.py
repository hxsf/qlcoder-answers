#! /usr/bin/env python
#coding:utf-8
import random
import sys
if sys.version_info[0] == 3:
    print ("Welcome to qlcoder!")
    print ("We find your Python version is python3.X")
    print ("But this script needs to be executed with Python2.X\n")
    exit()

random.seed(20)
def swap(m,n):
    return n,m
queryLimit = 3000000
out = open("solr_query.txt","w")

names = ["price", "saleNum", "favNum", "color", "size", "itemNum", "created_at", "dsr"]

price = [i for i in range(100,100000)]
saleNum = [i for i in range(0,50000)]
favNum = [i for i in range(0,100000)]
color = ["green","red","blue","black","grey","yellow","purple","white"]
size = [i for i in range(1,8)]
itemNum = [i for i in range(1,50000)]
created_at = [i for i in range(1302933621,1456725621,150)]
dsr = [i/10.0 for i in range(20,50)]
tagStr = "印花 新款 秋冬 纯色 字母 套装 套头 宽松 连帽 拼接 显瘦 拉链 条纹 加厚 修身 收腰 情侣 大码 撞色 加绒 清新 休闲 文艺 甜美 运动 学院 韩系 街头 通勤 OL 欧美 卡通 森系 复古 轻熟 民族 田园 简约 可爱 个性 聚酯纤维 涂层布 涤纶 毛呢布 锦纶 其他 迷彩布 聚酯 羊皮立领 双层领 堆堆领 连帽 翻领 其他 可脱卸帽 V领 圆领 口袋 拼接 品牌LOGO 拉链 系带 绣花 带毛领 字母 绑带 纽扣"
tag = tagStr.split(" ")

datas = [price, saleNum, favNum, color, size, itemNum, created_at, dsr]

ls = [i for i in range(len(names))]

for i in range(queryLimit):
    a,b = random.sample(tag, 2)
    Q = "(tag:*"+a+"* OR tag:*"+b+"*)"
    rd = random.sample(ls, 3)
    for j in rd:
        da = datas[j]
        m,n = random.sample(da, 2)
        if(m>n): m,n = swap(m,n)
        if(names[j]=="color"):
            Q += " AND " + names[j]+":"+str(m)
        else:
            Q += " AND " + names[j]+":["+str(m)+" TO "+str(n)+"]"
    out.write(Q+"\n")
