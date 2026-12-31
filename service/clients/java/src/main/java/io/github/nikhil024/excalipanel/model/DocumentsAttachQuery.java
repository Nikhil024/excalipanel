// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What documents.attach can be asked with. */
public final class DocumentsAttachQuery extends Thing {
    /** What the file is called. */
    public String name() {
        return read("name", String.class);
    }

    public DocumentsAttachQuery name(String value) {
        put("name", value);
        return this;
    }

    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public DocumentsAttachQuery draft(String value) {
        put("draft", value);
        return this;
    }
}
