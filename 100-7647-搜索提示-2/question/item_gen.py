#! /usr/bin/env python
#coding:utf-8
import random
import sys
if sys.version_info[0] == 3:
    print ("Welcome to qlcoder!")
    print ("We find your Python version is python3.X")
    print ("But this script needs to be executed with Python2.X\n")
    exit()

random.seed(10)
limitcnt = 3000000
out = open("solr_data.csv","w")
names = ["id", "price", "saleNum", "favNum", "color", "size", "itemNum", "created_at", "dsr", "tag"]

price = [i for i in range(100,100000)]
saleNum = [i for i in range(0,50000)]
favNum = [i for i in range(0,100000)]
color = ["green","red","blue","black","grey","yellow","purple","white","other"]
size = [i for i in range(1,8)]
itemNum = [i for i in range(1,50000)]
created_at = [i for i in range(1302933621,1456725621,150)]
dsr = [i/10.0 for i in range(20,50)]
tagStr = "印花 新款 秋冬 纯色 字母 套装 套头 宽松 连帽 拼接 显瘦 拉链 条纹 加厚 修身 收腰 情侣 大码 撞色 加绒 清新 休闲 文艺 甜美 运动 学院 韩系 街头 通勤 OL 欧美 卡通 森系 复古 轻熟 民族 田园 简约 可爱 个性 聚酯纤维 涂层布 涤纶 毛呢布 锦纶 其他 迷彩布 聚酯 羊皮立领 双层领 堆堆领 连帽 翻领 其他 可脱卸帽 V领 圆领 口袋 拼接 品牌LOGO 拉链 系带 绣花 带毛领 字母 绑带 纽扣"
tag = tagStr.split(" ")
taglen = len(tag)
tagls = [i for i in range(taglen)]

datas = [price, saleNum, favNum, color, size, itemNum, created_at, dsr]

for i in range(len(names)):
    out.write(names[i])
    if(i+1<len(names)): out.write(",")

for i in range(limitcnt):
    out.write("\n"+str(i))
    for da in datas:
        ra = random.randint(0,limitcnt)
        out.write("," + str(da[ra%len(da)]))
    ra = random.randint(2,5)
    ls = random.sample(tagls,ra)
    tagss = (","+str(tag[ls[0]]))
    for j in range(1,len(ls)):
        tagss += (" "+str(tag[ls[j]]))
    out.write(tagss)

out.close()
