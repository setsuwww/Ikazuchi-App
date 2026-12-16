# Ganti 'Vellllxml' dan emailnya dengan nama & email asli akun GitHub Vellllxml kamu
git commit --author="Vellllxml <reactloversjsx@gmail.com>" -m "feat(vue): update UI components and state management"

# Setelah berhasil, baru push
git push origin feat/vue-frontend

git config --global alias.vcommit '!f() { git commit --author="Vellllxml <reactloversjsx@gmail.com>" "$@"; }; f'
