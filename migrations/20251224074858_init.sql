CREATE TABLE todos (
  id UUID PRIMARY KEY,
  todo TEXT NOT NULL,
  status TEXT NOT NULL CHECK (status IN ('completed','active','draft')),
  "user" TEXT NOT NULL,
  complete_by TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
