const {Solar, HolidayUtil} = require("lunar-typescript")
const fs = require("node:fs")
const result=[]
for(let d=new Date(1990,0,1,12);d.getFullYear()<=2060;d.setDate(d.getDate()+1)){
 const date=[d.getFullYear(),d.getMonth()+1,d.getDate()]
 const s=Solar.fromYmd(...date), l=s.getLunar(), h=HolidayUtil.getHoliday(...date)
 const label=s.getFestivals()[0]?.replace('元旦节','元旦')||l.getFestivals()[0]||l.getJieQi()||(l.getDay()===1?l.getMonthInChinese()+'月':l.getDayInChinese())
 result.push((h?(h.isWork()?'班 ':'休 '):'')+label)
}
fs.writeFileSync(__dirname+"/src/calendar.txt",result.join('\n'))
