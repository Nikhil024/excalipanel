// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** An object that a team owns, and where that is. */
public final class OwnedObject extends Thing {
    public String id() {
        return read("id", String.class);
    }

    public OwnedObject id(String value) {
        put("id", value);
        return this;
    }

    public ObjectKind kind() {
        return read("kind", ObjectKind.class);
    }

    public OwnedObject kind(ObjectKind value) {
        put("kind", value);
        return this;
    }

    public String landscape() {
        return read("landscape", String.class);
    }

    public OwnedObject landscape(String value) {
        put("landscape", value);
        return this;
    }

    /** Whether only its teams change it. */
    public Boolean locked() {
        return read("locked", Boolean.class);
    }

    public OwnedObject locked(Boolean value) {
        put("locked", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public OwnedObject name(String value) {
        put("name", value);
        return this;
    }
}
