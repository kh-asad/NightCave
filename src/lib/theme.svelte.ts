import { bridge } from './bridge'

export type Choice = 'system' | 'light' | 'dark'
export const CHOICES: { value: Choice; text: string }[] = [
  { value: 'system', text: 'System' },
  { value: 'light', text: 'Light' },
  { value: 'dark', text: 'Dark' },
]

const saved = localStorage.getItem('theme')
let choice = $state<Choice>(saved === 'light' || saved === 'dark' ? saved : 'system')

function apply() {
  // every colour in app.css is a light-dark() pair, so this is all the page needs
  document.documentElement.style.colorScheme = choice === 'system' ? 'light dark' : choice
  bridge.setTheme(choice === 'system' ? null : choice).catch(console.error)
}
apply()

export const theme = {
  get choice() { return choice },
  set(v: Choice) {
    choice = v
    localStorage.setItem('theme', v)
    apply()
  },
}
