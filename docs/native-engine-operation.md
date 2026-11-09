# Motor nativo: configuração e validação

O motor acessa OpenAI API, ChatGPT Subscription, Claude Subscription e Anthropic
API diretamente pelos plugins. Não usa o executável Claude/Codex para essas
chamadas. Ferramentas e plugins ainda podem executar programas como git, gh, bw,
npx e o próprio shell. O adaptador legado e sua instalação no deploy foram removidos. As contas
são conectadas em Configurações → IA.

## Contas e modelos em IA

ChatGPT e Claude aceitam várias contas de assinatura e várias chaves de API.
O botão Adicionar conta reutiliza o formulário de Integrações. A conexão escolhida
na sessão determina a credencial do run; desconectá-la não transfere o run para
outra conta. Os catálogos das contas conectadas são reunidos sem duplicar modelos.

Modelos locais são checkpoints MLX baixados do Hugging Face, só em Apple
silicon. O seletor lista os já baixados, sugestões de `mlx-community` e Outro
modelo, sem restringir os nomes aceitos: o campo recebe `organização/nome` ou o
endereço da página do modelo (`huggingface.co/organização/nome`). O backend
baixa para `<dados locais>/models/mlx/<organização>/<nome>/` e o serve com
`mlx_lm.server`.

## Estilo e saída estruturada

Em `.superfik/settings.json` (projeto ou diretório do usuário):

```json
{
  "outputStyle": "Concise",
  "jsonSchema": {
    "type": "object",
    "properties": { "summary": { "type": "string" } },
    "required": ["summary"],
    "additionalProperties": false
  }
}
```

`jsonSchema` é opcional. O modelo entrega `StructuredOutput` com um campo
`result`; o runtime valida o valor e emite `EngineEvent::StructuredOutput`.
`TurnResponse.structured` guarda o JSON e o texto final o apresenta sem anexar
narração posterior ao JSON. Não se confunde esse evento com stdout de um CLI.

Estilos próprios ficam em `.superfik/output-styles/<nome>.md`; frontmatter
`keep-coding-instructions: true` conserva as instruções de engenharia. Settings e
estilos `.claude` existentes são lidos como compatibilidade. Configuração do
projeto prevalece sobre a do usuário; a nativa prevalece sobre a compatível.

Regras Markdown em `.superfik/rules`/`.claude/rules` podem ter `paths` como lista
de globs. Regras sem paths são globais. Ao descobrir regras novas para uma chamada,
o motor devolve as instruções antes de executar o lote; a próxima chamada já as
recebe no prompt. Modo Plan bloqueia mutações inclusive nas ferramentas MCP
internas. O prompt é identificado por `superfik-native/1`.

## Worker do servidor

`SUPERFIK_NATIVE_WORKER=/usr/local/bin/native-as-runner` seleciona o worker do
deploy. Execuções de membros remotos falham fechado se ele não estiver configurado.
O worker roda como `superfik-runner`; arquivos privados do backend ficam fora de
seu UID. Prompt/contexto, referências, Skill, ferramentas de arquivo/shell e MCP
stdio passam por essa fronteira. Chaves de modelo ficam no backend; credenciais
necessárias a uma ferramenta trafegam por stdin/configuração específica.

Os testes Docker comprovam essa fronteira de UID; não representam certificação de
isolamento completo entre processos de diferentes membros que compartilham o
mesmo runner.

## Testes reais opcionais

Os testes comuns usam inferência determinística e dependências controladas.
Para testar uma conta real já conectada em Configurações → Integrações:

```sh
SUPERFIK_LIVE_PROVIDER=claude-subscription \
  cargo test -p superfik-backend --test live_memory -- --ignored --nocapture
```

Os valores de `SUPERFIK_LIVE_PROVIDER` são os quatro identificadores do catálogo;
`SUPERFIK_LIVE_MODEL` permite escolher um modelo disponível nessa conta. Os
ensaios geram uso real do provedor. Em ambiente isolado, pode-se selecionar
`SUPERFIK_LIVE_CREDENTIAL_FILE` com uma credencial/configuração privada; não se
colocam tokens em argumentos, logs ou código. Os testes de plugins live podem
precisar também das contas de cada serviço externo.

O replay local de históricos requer seleção explícita do diretório:

```sh
SUPERFIK_LEGACY_AUDIT_DIR=/caminho/do/projeto/legado \
  cargo test -p superfik-native --test legacy_replay -- --ignored --nocapture
```

Ele apenas lê os JSONL e imprime contagens. O parser mantém a última cadeia
principal e seus resultados de ferramentas. Históricos inválidos geram erro;
não são tratados como sessões ausentes para apagar silenciosamente o resume.

## Importação administrativa de históricos remotos

O binário `superfik-session-migrate` importa exportações antigas sem iniciar
Claude Code nem fazer chamadas de modelo. Rode como o proprietário dos dados do
backend, com o serviço parado durante a manutenção e backup do diretório de
sessões. O destino é o diretório configurado no `FileSessions` do backend.
O importador não recebe pedidos pela API nem deduz o proprietário a partir de
IDs enviados pelo cliente. Um administrador precisa revisar o vínculo entre
organização, usuário autenticado, projeto e sessão usando registros confiáveis.

Crie um diretório de exportações com permissão `0700` e um manifesto `0600`:

```json
{
  "version": 1,
  "entries": [{
    "owner": {"Member": {
      "user": "11111111-1111-4111-8111-111111111111",
      "org": "22222222-2222-4222-8222-222222222222"
    }},
    "cwd": "/var/lib/superfik-runs/projeto",
    "session_id": "33333333-3333-4333-8333-333333333333",
    "source": "exportacao.jsonl",
    "sha256": "SUBSTITUIR_PELO_SHA256_DO_ARQUIVO_REVISADO",
    "format": "claude_jsonl"
  }]
}
```

Para dados locais, `owner` pode ser `"LocalOwner"`. `format` também aceita
`"native_json"`, um array serializado de `Message` nativo; ausente significa
`"claude_jsonl"`. Use o diretório real do projeto no servidor de destino; ele
precisa existir. Cada destino é separado por proprietário, diretório canônico e
ID da sessão. Não use IDs fictícios do exemplo em uma migração real.

```sh
superfik-session-migrate --manifest /privado/imports.json \
  --source-root /privado/exportacoes --sessions-dir /dados/native-sessions

superfik-session-migrate --manifest /privado/imports.json \
  --source-root /privado/exportacoes --sessions-dir /dados/native-sessions --apply
```

O primeiro comando apenas valida as fontes e os vínculos. `--apply` também
verifica conflitos existentes e publica arquivos privados sem sobrescrever.
Reimportação semanticamente igual é idempotente; conversa já continuada produz
conflito. O lote inteiro é validado antes da publicação, mas falhas de disco
podem interromper sua aplicação: corrija a causa e execute novamente. O comando
não oferece transação entre todos os arquivos. Há limites de 128 MiB por fonte,
256 MiB por lote e 10 mil entradas. Caminhos fora das exportações, symlinks que
escapam desse diretório, hashes incorretos e destinos repetidos são recusados.

Assinaturas de raciocínio têm origem registrada nas novas respostas. Ao trocar
de provedor, somente metadados compatíveis são reenviados; textos, ferramentas e
imagens continuam no histórico. A origem criptográfica de registros legados é
tratada como desconhecida, pois um CLI antigo pode ter usado um gateway.

## Instruções e agentes personalizados

A composição lê instruções dos ancestrais até o projeto e carrega instruções
aninhadas quando uma ferramenta acessa o caminho correspondente. Imports `@path`
são relativos ao arquivo, limitados ao diretório confiável, deduplicados e
limitados a cinco níveis; exemplos em código não são expandidos. Arquivos de
instrução têm limite de 1 MiB, com 4 MiB no conjunto importado. Regras aceitam
frontmatter YAML e globs com chaves, como `src/**/*.{ts,tsx}`; metadados inválidos
não viram regras globais por acidente.

Agentes personalizados aplicam `tools`, `disallowedTools`, `mcpServers`,
`permissionMode` (inclusive `dontAsk`), `maxTurns`, `model`, `effort`, `skills`,
`background`, `omitClaudeMd`, `autoCompactWindow`, `memory`, `isolation`,
`initialPrompt` e hooks. Ferramentas omitidas são bloqueadas mesmo que o modelo
invente uma chamada. Decisões de autorização de hooks não liberam ferramentas bloqueadas pelo modo
Plan nem pelo teto de permissões do pai. Os scripts de hook são programas
confiáveis configurados pelo usuário e executam com a identidade das ferramentas. Campos ou eventos de hook desconhecidos geram erro explícito.

O campo `effort` chega ao transporte dos quatro provedores em modelos compatíveis.
Responses recebe `reasoning.effort`; Anthropic/Claude Subscription recebem
`output_config.effort` em modelos que o suportam. Thinking adaptativo é usado
quando disponível; modelos antigos com orçamento explícito recebem um orçamento
proporcional ao esforço, dentro de `max_tokens`. Níveis recusados pelo catálogo
são rejeitados antes do HTTP. Modelos sem esse controle conservam o formato
compatível. Os arquivos Go vendorizados permanecem intactos; o controle de esforço
é uma extensão deliberada do runtime Rust ao contrato original.

## Memória, isolamento e agente principal

`memory: user`, `project` ou `local` cria uma memória própria do agente em
`.superfik/agent-memory` ou `.superfik/agent-memory-local`, com namespace de
proprietário e nome, inclusive no servidor. O índice `MEMORY.md` injeta no máximo
200 linhas/25 KB. Read, Write e Edit são habilitados quando a memória está ativa,
respeitando ferramentas explicitamente proibidas e as permissões do pai.
`autoMemoryEnabled: false` desativa esse comportamento; também são reconhecidos
`SUPERFIK_DISABLE_AUTO_MEMORY=1` e `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1`.

`isolation: worktree` cria um checkout Git destacado a partir do branch padrão
ou de HEAD se o branch padrão não estiver disponível. Subagentes removem o checkout
somente quando não há alterações nem commits novos. Arquivos e commits produzidos
são preservados, com o caminho no relatório. Cancelamento durante a criação tenta
limpar o checkout sem usar exclusão forçada; eventuais restos são identificados.
Comandos Git observam cancelamento e prazo; o worker executa essas operações com
o UID das ferramentas.

A configuração `agent` em settings seleciona uma definição como agente principal:

```json
{"agent":"reviewer","autoMemoryEnabled":true}
```

Nesse modo, `initialPrompt` entra apenas antes do primeiro turno. Uma invocação
`/skill argumentos` ou de comando Markdown em `.superfik/commands`/`.claude/commands`
é expandida antes da chamada ao modelo, com `$ARGUMENTS` substituído. Skills com
`disable-model-invocation: true` podem ser chamadas dessa forma explicitamente;
o modelo não pode iniciá-las por conta própria. `omitClaudeMd` e
`autoCompactWindow` aplicam-se aos subagentes; são ignorados no agente principal,
conforme o contrato público de referência.

O worktree do agente principal permanece durante toda a sessão, inclusive após
reiniciar o motor. Seu vínculo mínimo é salvo em arquivo privado separado do
transcript, com o mesmo escopo proprietário/projeto/sessão. A retomada verifica
projeto, diretório gerenciado e repositório Git compartilhado; se o checkout tiver
sido apagado, falha explicitamente. Uma falha de gravação do histórico não apaga
um checkout persistente existente. Esses worktrees não são removidos a cada prompt;
a limpeza posterior é uma tarefa administrativa explícita.

## Hooks suportados

Handlers `command`, `http`, `prompt` e `agent` operam nos eventos implementados:
PreToolUse, PostToolUse, PostToolUseFailure, PermissionRequest, Stop,
SubagentStart, SubagentStop, PreCompact, PostCompact, UserPromptSubmit,
SessionStart e SessionEnd. Eventos e combinações de handler não suportados são
recusados. Isso é um contrato explícito do Superfik, sem afirmar cobertura de
todas as opções e eventos adicionais do Claude Code.

Hooks de processo e HTTP passam pelo worker quando configurado. O ambiente usa
allowlist; headers HTTP só interpolam variáveis explicitamente listadas em
`allowed_env_vars` e disponíveis nessa identidade. Hooks de modelo usam a API já
autenticada e sua medição de uso; o tipo agent recebe apenas Read/Glob/Grep
permitidos pelo contexto pai. Há limites de tempo, tamanho de saída e turnos.
Read recusa pipes e dispositivos; arquivos lidos têm limite de 64 MiB.

Exit code 2 e decisões JSON podem bloquear uma ação. PreToolUse pode reescrever
argumentos; as regras de caminho e permissões são verificadas sobre os argumentos
novos. PermissionRequest pode permitir uma operação dentro do teto existente;
uma mudança de argumentos pede reemissão para passar novamente pelas regras.
PostToolUse pode substituir a saída e Stop pode exigir continuação do trabalho,
com `stop_hook_active` informado. Hooks Stop de um subagente são escopados a ele.
Processos descendentes não podem manter os pipes de um hook concluído abertos.

Referências de contrato: [subagentes](https://code.claude.com/docs/en/sub-agents),
[hooks](https://code.claude.com/docs/en/hooks),
[reasoning OpenAI](https://developers.openai.com/api/docs/guides/reasoning) e
[effort Anthropic](https://platform.claude.com/docs/en/build-with-claude/effort).

## Política ao trocar de modelo

A admissão do run não autoriza automaticamente outro modelo escolhido por uma
configuração de agente. O backend inclui um guard em memória, fora da serialização
e do worker. Ele consulta novamente a política para o modelo efetivo antes de
cada chamada de main, subagente, compactação e hook de modelo. Assim, a allowlist
e a recusa de tarifa desconhecida sob orçamento continuam válidas nessas trocas.
O ledger registra o uso das chamadas aprovadas; uma chamada recusada não inicia
inferência.
