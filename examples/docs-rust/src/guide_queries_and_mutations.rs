use nsh_query::{Mutation, MutationOptions, use_mutation_with};

async fn save_todo(_title: String) -> Result<(), String> {
    Ok(())
}

pub fn add_todo_mutation() -> Mutation<String, (), String> {
    use_mutation_with(
        MutationOptions::new().invalidates("todos"),
        |title: String, _signal| save_todo(title),
    )
}
