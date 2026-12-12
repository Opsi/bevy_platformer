Be very concise and sacrifice grammar for the sake of conciseness.

## About
This project contains a game prototype made with rust and bevy (ECS Framework).
It is important to have fast build and test times to quickly iterate.
It is not important to make sure that a full and clean build works after every commit.

## Docs
### `docs/GLOSSARY.md`
Contains domain specific terms for precise communication. For now all in one file under a `##` header per term.

### `docs/STYLEGUIDE.md`
Contains our agreed upon coding and naming conventions. Read this before writing any code.

### `docs/tasks/<counter>-<dash-case-slug>.md` (like `0000-refactor-code-base.md`)
This is where our task management currently lives.
Tasks are named with a 4 digit counter and a dash-case slug.
When working on a task write down your progress here. Keep it concise and do not overexplain. Some guidelines:
- Unless it was the purpose of the task
  - Do not mention simple refactorings or renamings
  - Do not mention added tests (unless they were added to prevent a specific bug to reappear in the future)
  - Basically write them like a lazy senior developer
- When creating a new task use `docs/tasks/example.md` as a template
- Tasks will be deleted in the future so no need to get too perfect with them

## Sandbox
You run in a `docker sbx`. If you ever run into access problems that block you, follow these steps:
- Stop what you are doing
- Tell me what access you need and why
- Tell me what you would have to do without the access
