const key = 'vice-language'
function choose(lang) {
  document.documentElement.lang = lang
  try { localStorage.setItem(key, lang) } catch {}
}
let language = navigator.language.startsWith('zh') ? 'zh-CN' : 'en'
try { language = localStorage.getItem(key) || language } catch {}
choose(language === 'en' ? 'en' : 'zh-CN')
document.querySelector('#lang').onclick = () => choose(document.documentElement.lang === 'en' ? 'zh-CN' : 'en')
const video = document.querySelector('video')
document.querySelectorAll('[data-time]').forEach(button => {
  button.addEventListener('click', () => {
    video.currentTime = Number(button.dataset.time)
    video.scrollIntoView({block: 'center'})
    video.play().catch(() => video.focus())
  })
})
