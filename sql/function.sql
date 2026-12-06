CREATE OR REPLACE FUNCTION public.delete_session_id()
  RETURNS trigger
  LANGUAGE plpgsql
  AS $function$
    BEGIN
       DELETE FROM Sessions WHERE expires_at < now(); RETURN NULL;
    END;
  $function$;
