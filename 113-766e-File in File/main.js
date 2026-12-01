const fs = require('fs')
const path = require('path')

const imageDirectory = process.argv[2] || path.join(__dirname, 'imgs')
const data = fs.readFileSync(path.join(__dirname, 'question', 'rf.data'))
fs.mkdirSync(imageDirectory, { recursive: true })

let offset = 0
let index = 1000
let exported = 0
while (offset < data.length && data[offset] !== 2) {
    const flag = data[offset]
    if ((flag !== 0 && flag !== 1) || offset + 5 > data.length)
        throw new Error(`Invalid record at ${offset}`)

    const size = data.readUInt32BE(offset + 1)
    const start = offset + 5
    if (start + size > data.length)
        throw new Error(`Truncated record at ${offset}`)

    if (flag === 0) {
        fs.writeFileSync(path.join(imageDirectory, `${index}_0`), data.subarray(start, start + size))
        exported++
    }
    offset = start + size
    index++
}
if (data[offset] !== 2)
    throw new Error('Missing end of data marker')
console.log(`Exported ${exported} files`)
