// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What work.guard can be asked with. */
public final class WorkGuardQuery extends Thing {
    /** From the top of the repository on. */
    public String path() {
        return read("path", String.class);
    }

    public WorkGuardQuery path(String value) {
        put("path", value);
        return this;
    }

    /** The name, the address or the id of the repository. Only needed if there are several. */
    public String repository() {
        return read("repository", String.class);
    }

    public WorkGuardQuery repository(String value) {
        put("repository", value);
        return this;
    }

    /** Your own session, which isn't told of. */
    public String session() {
        return read("session", String.class);
    }

    public WorkGuardQuery session(String value) {
        put("session", value);
        return this;
    }
}
