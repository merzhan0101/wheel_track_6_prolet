const form = document.getElementById('form_login');
const msg = document.getElementById('auth');
const pass = document.getElementById('password');

document.getElementById('show_password').addEventListener('change', (e) => {
    pass.type = e.target.checked ? 'text' : 'password';
});

form.addEventListener('submit', async (e) => {
    e.preventDefault();
    msg.textContent = '';
    try {
        const res = await fetch('/login', {
            method: 'POST',
            headers: { 'Content-Type': 'application/x-www-form-urlencoded' },
            body: new URLSearchParams(new FormData(form)),
        });
        const data = await res.json();
        if (!res.ok) {
            msg.textContent = data.error || 'Ошибка авторизации';
            return;
        }
        // после подключения БД здесь будет переход на главную страницу
    } catch (err) {
        msg.textContent = 'Нет связи с сервером';
    }
});