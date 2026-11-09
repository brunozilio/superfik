# Plugins de provedores

Em **Configurações → Integrações**, instale o plugin e conecte a conta:

| Plugin | Identificador | Autenticação |
| --- | --- | --- |
| OpenAI API | `openai` | API key da plataforma OpenAI; endpoint pré-preenchido |
| ChatGPT Subscription | `openai-subscription` | Login no navegador com a assinatura ChatGPT |
| Claude Subscription | `claude-subscription` | Login no navegador com a assinatura Claude |
| Anthropic API | `anthropic` | API key da plataforma Anthropic |

Após conectar ou desconectar, o seletor consulta novamente os modelos. Cada
modelo indica o provedor para diferenciar API e assinatura. O motor que executa
as conversas é o Superfik nativo.

O callback do ChatGPT usa `http://localhost:1455/auth/callback`; o do Claude usa
`http://localhost:<porta-livre>/callback`. O navegador deve conseguir alcançar o
computador em que o backend está rodando. O fluxo espera até cinco minutos.

As credenciais permanecem no SecretStore do backend (Keychain local ou arquivo
selado do servidor). Tokens são renovados antes de vencer, e a rotação é salva
para a próxima execução. O adaptador ChatGPT também renova uma vez após 401.
Os eventos enviados à interface não incluem chaves nem tokens.

## Origem e integração

A integração fica em:

- `superfik-plugins/src/providers`: configurações, OAuth, headers e montagem de
  requisições de cada provedor.
- `superfik-native/src/model/providers`: o IO desses contratos: montagem
  de requisições, catálogo, transcrição e negociação SDP do ChatGPT.
- `superfik-backend/src/plugins/model_providers.rs`: armazenamento de credenciais,
  integração com o catálogo, callback e descoberta de modelos.
- `superfik-plugins/catalog`: os quatro manifests usados pela interface existente.

O catálogo mantém os filtros da OpenAI, o `client_version=0.0.0` do Codex,
contexto e limites retornados pela conta, paginação da Anthropic com proteção
contra cursor repetido e o fallback curado do Claude para resposta válida vazia.
Erros HTTP ou JSON inválido não são convertidos em catálogo fictício.

Os métodos auxiliares `ProviderClient::transcribe` e `realtime_call` preservam os
contratos de áudio dos plugins. Eles estão disponíveis no adaptador; esta mudança
não altera a configuração dos modelos locais de voz do aplicativo.

## Validação reproduzível

Testes locais, sem credenciais reais:

```sh
cargo test -p superfik-core -p superfik-native -p superfik-oauth -p superfik-plugins
cargo test -p superfik-backend -p superfik-client --lib --no-default-features
```

Login real, disponibilidade de modelos e limites de uma conta real exigem
conectar a conta na interface.
