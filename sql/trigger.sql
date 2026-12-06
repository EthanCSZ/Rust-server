CREATE TRIGGER delete_session_id
AFTER INSERT ON public.sessions
FOR EACH STATEMENT
EXECUTE FUNCTION delete_session_id();
