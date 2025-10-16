import 'dotenv/config'
import { csTable, csColumn, protect } from '@cipherstash/protect'
import { writeFileSync } from 'node:fs'
import data from './cpix.json'

// The schema is used for the bulk interfaces to encrypt entire objects at once.
const table = csTable('cpix', {
  sealed_key: csColumn('sealed_key'),
})

const client = await protect({
  schemas: [table],
})

// At the moment, Protect.js can only encrypt strings, so we need to convert the sealed_key to a string.
const dataToEncrypt = data.rules.map((d) => ({
  ...d,
  sealed_key: d.sealed_key ? JSON.stringify(d.sealed_key) : null,
}))

// @ts-ignore - mvp - not worrying about the type here
const result = await client.bulkEncryptModels(dataToEncrypt, table)

if (result.failure) {
  console.error(result.failure)
  throw new Error(result.failure.message)
}

// We reconstruct the CPIX structure with the encrypted data which will be stored in the MySQL database.
const dataToStoreInMySQL = {
  ...data,
  // @ts-ignore - mvp - not worrying about the type here
  rules: result.data.map((d) => {
    return {
      ...d,
      // @ts-ignore - mvp - not worrying about the type here
      sealed_key: d.sealed_key ? d.sealed_key?.c : null,
    }
  }),
}

// Mock storing the data in a database via outputing the results to a JSON file.
const filePath = './output.json'
writeFileSync(filePath, JSON.stringify(dataToStoreInMySQL, null, 2))

console.log('🔒 Data has been saved to', filePath)
