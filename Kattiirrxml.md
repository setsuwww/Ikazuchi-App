# Ganti 'Kattiirrxml' dan emailnya dengan nama & email asli akun GitHub Kattiirrxml kamu
git commit --author="Kattiirrxml <setsuprojectonly@gmail.com>" -m "feat(vue): update UI components and state management"

# Setelah berhasil, baru push
git push origin feat/vue-frontend

git config --global alias.vcommit '!f() { git commit --author="Kattiirrxml <setsuprojectonly@gmail.com>" "$@"; }; f'
