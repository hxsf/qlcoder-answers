const fs = require('node:fs')
const path = require('node:path')
const lyric = fs.readFileSync(path.join(__dirname, 'question', 'lyrics.txt'), 'utf8').trimEnd()
const str1 = '^' + lyric + '|'

function bwt (str) {
    var arr = str.split('')
    var res = [str]
    for (var i = 1; i < arr.length; i++) {
        arr.unshift(arr.pop())
        res.push(arr.join(''))
    }
    res = res.sort()
    var ret = ""
    for (var item of res) {
        ret += item[item.length - 1]
    }
    return ret
}

function RLC (str) {
    let ret = ""
    for (const [run] of str.matchAll(/(.)\1*/g)) {
        let remaining = run.length
        while (remaining > 0) {
            const size = Math.min(remaining, 9)
            ret += run[0] + size
            remaining -= size
        }
    }
    return ret
}

console.log(RLC(bwt(str1)))
