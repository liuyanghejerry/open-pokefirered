# 祈愿的对象、倒计时与实时结算

修正原ent_wish复活0HP、满血无提示及缺少原祈愿者名字的问题。Wish保存原队伍持有者的显示名字，换人后仍显示该名字；TRANSFORM取原party/敌方原始Mon名字，受益者结果页也遵循原昵称宏，不使用变身后的种族名。位置计数设2、当回合末减1，下一回合减至0才兑现。兑现回复当前上场者maxHP/2（至少1），不是祈愿者的maxHP/2。计数到期而当前HP0时消耗计数、不复活、不提示。

回复分支沿用native heal控制器kind3：General_WishHeal（替身按General规则跳过）→原 `{caster}'s WISH / came true!`→64等待→当前受益者血条→实际HP/party/低HP音效写回→确认→`{recipient} regained / health!`→64等待，之后才进入天气及其他槽。满血分支无动画/血条：祈愿兑现提示→64等待→额外32 pause→`{recipient}'s / HP is full!`→64等待。A/B只完成打印，不能越过等待或控制器。删除出招阶段原作并不存在的“It made a wish!”。

原C血条10组538 callback，覆盖max7/47/48/180/714、1HP及max-1封顶；80实际update组合（双方×Sub×文字速度×10血量）对照4304 callback并检查二次结果页、替身和active Bide不变。满血双方max1/47/180的两页及32pause、死亡计数不复活、原祈愿者昵称/换人/TRANSFORM名字与受益者maxHP测试通过。原wish顺序文本定位改为原came true文案，既有逻辑测试保留。

限度：原CastWish自身move-end完整controller、双打Wish对象/控制器、其他berry/Wish以外持续伤害、分组侧计时器、Future Sight与完整剧情活动平台验收仍需继续；没有完整ARM动画逐帧对比。

最终全量、Linux/Web终态、私有v57 JIRACHI63 STAR施放WISH后换原ODDISH18 BUD的七阶段实机图、保存与hash见assets/recreation-wish/acceptance.json。原存档不改动，无提交、合并或部署。
