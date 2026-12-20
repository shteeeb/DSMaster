app-name = DSMaster

action-cancel = Cancelar
action-save = Salvar
action-close = Fechar
action-apply = Aplicar
action-reset = Restaurar
action-delete = Excluir
action-remove = Remover
action-add = Adicionar
action-browse = Procurar
action-open = Abrir
action-copy = Copiar
action-copied = Copiado
action-done = Concluído
action-confirm = Confirmar
action-enable = Ativar
action-disable = Desativar
action-refresh = Atualizar
action-retry = Tentar novamente
action-dismiss = Dispensar
action-dismiss-esc = Dispensar (Esc)
action-disconnect = Desconectar
action-later = Mais tarde
action-not-now = Agora não
action-import = Importar

state-on = Ligado
state-off = Desligado
state-enabled = Ativado
state-disabled = Desativado
state-auto = Automático
state-none = Nenhum
state-default = Padrão
state-active = Ativo
state-ready = Pronto
state-idle = Inativo
state-connected = Conectado
state-disconnected = Desconectado
state-unknown = Desconhecido
state-charging = Carregando

emu-passthrough = Conexão direta
emu-off = Desligado
emu-xbox360 = Xbox 360
emu-ds4 = DualShock 4
emu-ds4-short = DS4
emu-dualsense = DualSense

audio-route-bt-audio = Áudio Bluetooth
audio-route-bt-haptics = Resposta tátil Bluetooth
audio-route-headset = Fones com microfone
audio-route-usb = Áudio USB
audio-route-idle = Inativo

platform-vds-missing-notice = { $os ->
    [windows] usbip-win2 não foi detectado. Instale vadimgrn/usbip-win2 para usar o DualSense virtual.
    [macos] A emulação de DualSense não está disponível no macOS. Use a conexão direta.
   *[linux] Para emular um DualShock 4 ou DualSense, configure o DualSense virtual em Configurações → Permissões do sistema.
}

platform-vigem-missing-notice = { $os ->
    [windows] ViGEmBus não foi detectado. Instale Nefarius ViGEmBus.
    [macos] A emulação de comandos não está disponível no macOS. Use a conexão direta.
   *[linux] Para emular um comando Xbox 360, configure Comandos virtuais em Configurações → Permissões do sistema.
}

platform-vds-tooltip-ready = { $os ->
    [windows] Emular um DualSense USB virtual via usbip-win2
   *[linux] Emular um DualSense virtual
}

platform-vds-tooltip-missing = { $os ->
    [windows] Requer a instalação manual do driver usbip-win2 (vadimgrn/usbip-win2)
    [macos] Indisponível no macOS. Use a conexão direta.
   *[linux] Configure as permissões em Configurações → Permissões do sistema.
}

platform-cloak-unavailable-notice = { $os ->
    [windows] O driver HidHide não está instalado
    [macos] O macOS não permite ocultar o comando físico
   *[linux] Configure as permissões em Configurações → Permissões do sistema para ocultar o comando.
}

platform-cloak-error-prefix = { $os ->
    [windows] Erro do HidHide
   *[linux] Não foi possível ocultar o comando
}

platform-cloak-tooltip-on = { $os ->
    [windows] O HidHide ocultou o DualSense físico. Clique para voltar a exibi-lo.
   *[linux] O DualSense físico está oculto para jogos e aplicativos. Clique para voltar a exibi-lo.
}

platform-cloak-tooltip-off = { $os ->
    [windows] Oculta o DualSense físico com HidHide para evitar entradas duplicadas
    [macos] O macOS não permite ocultar o DualSense físico
   *[linux] Oculta o DualSense físico dos jogos para evitar entradas duplicadas
}

platform-audio-device-card-title = { $os ->
    [windows] Dispositivo de áudio do Windows (alto-falante e microfone)
    [macos] Dispositivo de áudio do sistema (CoreAudio)
   *[linux] Dispositivo de áudio do sistema (PipeWire ou PulseAudio)
}

platform-audio-device-requirement = { $os ->
    [windows] O driver usbip-win2 é necessário para registrar dispositivos de áudio virtuais no Windows.
    [macos] É necessário um plug-in HAL do CoreAudio para criar dispositivos de áudio virtuais no macOS.
   *[linux] São necessárias permissões do dispositivo para criar os dispositivos de áudio do DualSense.
}

platform-usb-mic-note = { $os ->
    [windows] Via USB, o microfone do comando funciona como um microfone USB comum. Selecione “DualSense Wireless Controller” como entrada nas configurações de som do Windows ou no aplicativo. O medidor acima mostra o microfone Bluetooth.
    [macos] Para usar o microfone do comando via USB, selecione “DualSense Wireless Controller” como entrada em Ajustes do Sistema → Som ou no aplicativo.
   *[linux] Para usar o microfone do comando via USB, selecione “DualSense Wireless Controller” como entrada nas configurações de som ou no aplicativo.
}

platform-open-driver-settings = { $os ->
    [windows] Abrir configurações de drivers
   *[linux] Abrir configurações de permissões
}

platform-audio-cloak-warning = { $os ->
    [windows] Oculte o comando físico com HidHide e ative um comando virtual para usar o microfone Bluetooth sem provocar entradas indesejadas no Steam.
    [macos] Conecte via USB para usar o microfone do DualSense diretamente nos ajustes de som do macOS.
   *[linux] Oculte o comando físico e ative um virtual para usar o microfone Bluetooth sem duplicar entradas nos jogos. O Steam Input ainda pode detectar o comando.
}

platform-audio-speaker-desc = { $os ->
    [windows] Registra uma saída de alto-falante nas configurações de som do Windows
    [macos] Saída de alto-falante virtual. Requer um plug-in HAL do CoreAudio no macOS.
   *[linux] Cria uma saída de alto-falante DualSense no PipeWire ou PulseAudio
}

platform-audio-mic-desc = { $os ->
    [windows] Registra uma entrada de microfone nas configurações de som do Windows
    [macos] Entrada de microfone virtual. Requer um plug-in HAL do CoreAudio no macOS.
   *[linux] Cria uma entrada de microfone DualSense no PipeWire ou PulseAudio
}

platform-sys-mic-badge = { $os ->
    [windows] Microfone do Windows
    [macos] Microfone do Mac
   *[linux] Microfone do sistema
}

platform-sys-mic-toggle-title = { $os ->
    [windows] O botão do microfone controla o microfone do Windows
   *[linux] O botão do microfone controla o microfone do sistema
}

platform-sys-mic-toggle-desc = { $os ->
    [windows] Silencia ou reativa o microfone padrão do Windows e sincroniza o LED laranja. Desativa o remapeamento do botão de silenciar.
    [macos] Silencia ou reativa o microfone padrão do CoreAudio e sincroniza o LED laranja. Desativa o remapeamento do botão de silenciar.
   *[linux] Silencia ou reativa o microfone padrão do PipeWire ou PulseAudio e sincroniza o LED laranja. Desativa o remapeamento do botão de silenciar.
}

platform-sys-mic-locked-info = { $os ->
    [windows] O botão de silenciar controla o microfone do Windows. Desative a opção acima para alterar o mapeamento ou o atalho.
   *[linux] O botão de silenciar controla o microfone do sistema. Desative a opção acima para alterar o mapeamento ou o atalho.
}

platform-hotkey-record-prompt = { $os ->
    [windows] Pressione qualquer tecla… (Esc cancela)
   *[linux] Pressione qualquer tecla nesta janela… (Esc cancela)
}

platform-macro-step-record-prompt = { $os ->
    [windows] Pressione a tecla desta etapa… (Esc cancela)
   *[linux] Pressione a tecla desta etapa nesta janela… (Esc cancela)
}

platform-separate-battery-tray-desc = { $os ->
    [windows] Mostra a carga em um ícone separado enquanto houver um comando conectado. Fixe o ícone uma vez para ocultá-lo ao desconectar.
    [macos] Mostra a carga em um ícone separado na barra de menus enquanto houver um comando conectado.
   *[linux] Mostra a carga em um ícone separado na área de notificação enquanto houver um comando conectado.
}

platform-run-at-startup-title = { $os ->
    [windows] Iniciar com o Windows
   *[linux] Iniciar ao entrar no sistema
}

platform-run-at-startup-desc = { $os ->
    [windows] Inicia o DSMaster automaticamente ao entrar no Windows
    [macos] Inicia o DSMaster automaticamente ao entrar no macOS
   *[linux] Inicia o DSMaster automaticamente ao entrar no sistema
}

platform-run-at-startup-error-prefix = { $os ->
    [windows] Erro no registro de inicialização
    [macos] Erro no item de início de sessão
   *[linux] Erro de inicialização automática
}

platform-drivers-card-title = { $os ->
    [windows] Drivers do sistema
   *[linux] Permissões do sistema
}

platform-settings-subtitle = { $os ->
    [windows] Inicialização, notificações, integrações, drivers do sistema e configuração local
   *[linux] Inicialização, notificações, integrações, permissões do sistema e configuração local
}

platform-vigem-row-title = { $os ->
    [windows] ViGEmBus
    [macos] Acessibilidade
   *[linux] Comandos virtuais
}

platform-vigem-row-desc = { $os ->
    [windows] Emula comandos Xbox 360 e DualShock 4
    [macos] Necessária para enviar comandos de mouse, teclado e teclas de mídia pelos botões remapeados
   *[linux] Permite emular um comando Xbox 360, um mouse e um teclado
}

platform-hidhide-row-title = { $os ->
    [windows] HidHide
    [macos] Monitoramento de Entrada
   *[linux] Acesso ao comando
}

platform-hidhide-row-desc = { $os ->
    [windows] Oculta o DualSense físico para evitar entradas duplicadas
    [macos] Necessário para ler sinais do DualSense por USB e Bluetooth
   *[linux] Permite ao DSMaster ler o DualSense e ocultá-lo dos jogos para evitar entradas duplicadas
}

platform-hidhide-row-desc-arm64 = Oculta o DualSense físico para evitar entradas duplicadas · Instalação manual no ARM64 (abre o guia)

platform-vds-row-title = { $os ->
    [windows] usbip-win2
    [macos] Comandos virtuais e ocultação
   *[linux] DualSense virtual
}

platform-vds-row-desc = { $os ->
    [windows] Host USB virtual para emular DualSense · Use a conexão direta com sistemas antitrapaça mais restritos
    [macos] A emulação de Xbox 360, DS4 e DualSense e a ocultação do comando são indisponíveis no macOS. Use a conexão direta.
   *[linux] Permite emular um DualShock 4 ou DualSense · Use a conexão direta com sistemas antitrapaça mais restritos
}

platform-driver-install-button = { $os ->
    [windows] Instalar
    [macos] Abrir Ajustes do Sistema
   *[linux] Configurar permissões
}

platform-driver-status-ok = { $os ->
    [windows] Instalado
    [macos] Concedida
   *[linux] Pronto
}

platform-driver-status-missing = { $os ->
    [windows] Ausente
    [macos] Não concedida
   *[linux] Sem acesso
}

platform-driver-phase-downloading = { $os ->
    [windows] Baixando…
    [macos] Abrindo…
   *[linux] Preparando…
}

platform-driver-phase-running = { $os ->
    [windows] Instalando…
    [macos] Abrindo…
   *[linux] Autorizando…
}

platform-drivers-missing-hint = { $os ->
    [windows] Clique em Instalar no driver ausente para executar o instalador oficial
    [macos] Abra os Ajustes do Sistema e conceda ao DSMaster as permissões de Monitoramento de Entrada e Acessibilidade
   *[linux] Configure as permissões para dar ao DSMaster acesso ao comando. A senha será solicitada uma vez.
}

platform-drivers-refreshed-notice = { $os ->
    [windows] Status dos drivers atualizado
   *[linux] Status das permissões atualizado
}

platform-custom-popup-desc = { $os ->
    [windows] Mostra a notificação flutuante do DSMaster no lugar das notificações padrão do Windows
    [macos] Mostra notificações sobre o comando com som opcional
   *[linux] Mostra a notificação flutuante do DSMaster no lugar das notificações padrão da área de trabalho
}

platform-driver-install-started = { $os ->
    [windows] Baixando o instalador de { $name }…
    [macos] Abrindo Ajustes do Sistema…
   *[linux] Preparando as permissões do dispositivo…
}

platform-driver-install-running = { $os ->
    [windows] Executando o instalador de { $name }…
    [macos] Abrindo Privacidade e Segurança nos Ajustes do Sistema…
   *[linux] Aguardando sua senha…
}

platform-driver-installed-restart = { $os ->
    [windows] { $name } foi instalado. Reinicie o DSMaster para ativar Xbox 360 e DS4.
    [macos] Os Ajustes do Sistema foram abertos. Conceda a permissão e reinicie o DSMaster se solicitado.
   *[linux] As permissões foram configuradas. Reconecte o comando para aplicá-las.
}

platform-driver-installed = { $os ->
    [windows] { $name } foi instalado
    [macos] Os Ajustes do Sistema foram abertos. Conceda a permissão e reinicie o DSMaster se solicitado.
   *[linux] As permissões foram configuradas. Reconecte o comando para aplicá-las.
}

platform-driver-install-incomplete = { $os ->
    [windows] O instalador de { $name } foi fechado. Verifique novamente ou reinicie o computador se solicitado.
    [macos] Os Ajustes do Sistema foram abertos. Conceda as permissões de Monitoramento de Entrada e Acessibilidade ao DSMaster.
   *[linux] A configuração terminou, mas o acesso ainda não está ativo. Reconecte o comando ou volte a entrar no sistema e clique em Verificar novamente.
}

platform-driver-install-failed = { $os ->
    [windows] Falha ao instalar { $name }: { $err }
   *[linux] Falha ao configurar as permissões: { $err }
}

platform-driver-footer-downloading = { $os ->
    [windows] Baixando o instalador oficial de { $name }…
    [macos] Abrindo Ajustes do Sistema…
   *[linux] Preparando a configuração das permissões…
}

platform-driver-footer-running = { $os ->
    [windows] Conclua a instalação de { $name } para continuar
    [macos] Ative o DSMaster em Ajustes do Sistema → Privacidade e Segurança
   *[linux] Digite sua senha quando solicitado para concluir a configuração
}

action-select = Selecionar…
notice-tray-unavailable-minimized = Área de notificação não detectada. A janela foi minimizada.
notice-reset-to-default = Valor padrão restaurado
