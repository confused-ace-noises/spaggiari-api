pub trait FlattenResult {
    type Output;

    fn flatten(self) -> Self::Output;
}

impl<T, E1, E2> FlattenResult for Result<Result<T, E1>, E2> 
where
    E2: From<E1>
{
    type Output = Result<T, E2>;

    fn flatten(self) -> Self::Output {
        match self {
            Ok(Ok(t)) => Ok(t),
            Ok(Err(e1)) => Err(e1.into()),
            Err(e2) => Err(e2),
        }
    }
}