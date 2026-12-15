import 'bootstrap';
import { createApp } from 'vue';
import CsgtSidebar from '@csgt/sidebar/vue';

const app = createApp({});

// Registers csgt-layout, csgt-menu, csgt-account-menu and sidebar-search.
app.use(CsgtSidebar);

// Register page components here, e.g. app.component('users-index', UsersIndex);

const root = document.getElementById('app');
if (root) {
    app.mount(root);
}
