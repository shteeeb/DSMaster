settings-title = Configurações

settings-tab-general = Geral
settings-tab-drivers = { $os ->
    [windows] Drivers
   *[linux] Permissões
}
settings-tab-integrations = Integrações
settings-tab-updates = Atualizações e dados

settings-language-title = Idioma
settings-language-desc = Selecione o idioma da interface do DSMaster
settings-language-system = Idioma do sistema

enum-theme-dark = Escuro
enum-theme-light = Claro
enum-theme-system = Sistema

enum-appear-auto-white = Automático (branco)
enum-appear-auto-black = Automático (preto)
enum-appear-ds-white = DS branco
enum-appear-ds-black = DS preto
enum-appear-edge-white = Edge branco
enum-appear-edge-black = Edge preto

settings-appearance-title = Aparência
settings-appearance-subtitle = Paleta, cor de destaque, tema do sistema e imagem do comando nas notificações
settings-appearance-mode = Modo de aparência
settings-appearance-mode-desc = Escolha o modo escuro, claro ou o tema do sistema
settings-palette-title = Paleta de cores
settings-palette-desc = Cada cartão mostra como o DSMaster fica com essa paleta.
settings-accent-title = Cor de destaque
settings-accent-default-tip = Usar a cor de destaque de { $palette } ({ $accent })
settings-accent-lightbar = Barra de luz
settings-accent-lightbar-tip = Usar a cor da barra de luz do perfil ativo com contraste adequado
settings-accent-desc-lightbar-active = Cor da barra de luz do perfil ativo, com contraste ajustado
settings-accent-desc-lightbar-fallback = Usando a cor padrão da paleta. Ative uma cor fixa ou reativa em Iluminação.
settings-accent-desc-default = Usando a cor de destaque da paleta ativa
settings-accent-desc-custom = Aplica-se a interruptores, controles deslizantes, abas ativas e contornos de foco
settings-popup-art-title = Imagem do comando na notificação
settings-popup-art-desc = Detecta automaticamente DualSense ou Edge. Você pode escolher branco, preto ou um modelo específico.
settings-reduce-motion-title = Reduzir animações
settings-reduce-motion-desc = Desativa as animações dos controles, a entrada sequencial dos cartões e as transições discretas

settings-startup-title = Inicialização e área de notificação
settings-no-tray-title = Área de notificação não detectada
settings-no-tray-body = Ao fechar a janela, o DSMaster será encerrado.
settings-work-bg-title = Executar em segundo plano
settings-work-bg-desc = Mantém o DSMaster em execução na área de notificação quando a janela é fechada
settings-start-min-title = Iniciar minimizado
settings-start-min-desc = Inicia na área de notificação sem abrir a janela
settings-sep-batt-title = Ícone separado de bateria
settings-hide-to-tray = Ocultar na área de notificação

settings-drivers-recheck = Verificar novamente
settings-drivers-finishing = Finalizando…
settings-drivers-refreshing = Atualizando o status de { $name }…
settings-drivers-installing-title = { $os ->
    [windows] Instalando driver
   *[linux] Configurando permissões
}
settings-drivers-action-rec = Ação recomendada
settings-drivers-not-supported = Sem suporte
settings-active-hw-title = Dispositivos ativos
settings-active-hw-desc = Comandos detectados por USB ou Bluetooth
settings-active-hw-none = Nenhum comando detectado
settings-active-hw-multi = { $count } conectados · { $model } ({ $transport })

settings-notif-title = Notificações
settings-notif-test = Testar notificação
settings-notif-desktop-title = Notificações do sistema
settings-notif-desktop-desc = Notifica quando um comando é conectado, desconectado ou fica com pouca carga
settings-notif-custom-title = Notificações flutuantes personalizadas
settings-notif-sound-title = Som de notificação personalizado
settings-notif-sound-desc = Reproduz o som personalizado quando a notificação do comando é exibida
settings-notif-vol-label = Volume do som da notificação
settings-notif-size-title = Tamanho da notificação personalizada
settings-notif-size-desc = Escala atual: { $scale }%
settings-notif-conn-title = Alertas de conexão e desconexão
settings-notif-conn-desc = Notifica quando um DualSense é conectado ou desconectado
settings-notif-low-title = Alertas de bateria fraca
settings-notif-low-desc = Avisa quando a carga da bateria atinge o limite indicado

settings-integrations-title = Integrações (CemuHook e mods do DSX)
settings-dsu-title = Servidor CemuHook / DSU
settings-dsu-desc = Envia dados calibrados do giroscópio e do acelerômetro e dados do touchpad a emuladores (Cemu, Dolphin, Ryujinx, RPCS3)
settings-dsu-listening = { $clients ->
    [one] Escutando em 127.0.0.1:{ $port } · 1 cliente
   *[other] Escutando em 127.0.0.1:{ $port } · { $clients } clientes
}
settings-starting-on-port = Iniciando na porta { $port }
settings-dsx-title = Servidor UDP para mods do DSX
settings-dsx-desc = Escuta na porta UDP do DSX (6969) para que mods dos jogos controlem os gatilhos adaptáveis e os LEDs
settings-dsx-state-active = Controle por mod ativo
settings-dsx-state-waiting = Aguardando mods
settings-dsx-listening = Escutando em 127.0.0.1:{ $port } · { $state } ({ $packets } pacotes)
settings-dsx-reset-btn = Remover controle pelo mod
settings-dsx-reset-notice = Controle pelo mod do DSX removido

settings-updates-title = Atualizações
settings-updates-checking = Verificando…
settings-updates-updating = Atualizando…
settings-updates-check-now = Verificar agora
settings-updates-ready = O DSMaster v{ $version } está pronto
settings-updates-verified = Verificado com as somas SHA-256 do GitHub Releases.
settings-updates-auto-title = Verificar atualizações ao iniciar
settings-updates-auto-desc = Verifica em segundo plano se há novas versões no GitHub Releases
settings-updates-installed-title = Versão instalada
settings-updates-installed-desc = Fonte: GitHub Releases (tassak-dozu/DSMaster)

settings-config-title = Configuração e dados
settings-config-subtitle = Perfis e preferências são salvos localmente em formato TOML
settings-config-open-folder = Abrir pasta de configuração
settings-config-open-failed = Não foi possível abrir a pasta: { $err }
settings-config-reload = Recarregar do disco
settings-config-reloaded = Configuração recarregada
settings-config-reset = Restaurar todas as configurações
settings-config-reset-done = Configurações padrão restauradas

updater-available-notice = Atualização disponível: v{ $version }
updater-up-to-date = Atualizado
updater-up-to-date-notice = O DSMaster v{ $version } está atualizado
updater-downloading = Baixando o DSMaster v{ $version }…
updater-verifying = Verificando a soma SHA-256 da versão v{ $version }…
updater-extracting = Extraindo o DSMaster v{ $version }…
updater-failed = Falha ao atualizar: { $err }
updater-phase-downloading = Baixando…
updater-phase-verifying = Verificando…
updater-phase-extracting = Extraindo…
updater-phase-restarting = Reiniciando…
updater-phase-failed = Falhou

updater-checking-releases = Verificando no GitHub Releases…
