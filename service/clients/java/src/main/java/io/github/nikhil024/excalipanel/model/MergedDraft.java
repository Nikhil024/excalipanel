// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class MergedDraft extends Thing {
    /** All conflicts, with what was chosen for them. */
    public List<DraftConflict> conflicts() {
        return readList("conflicts", DraftConflict.class);
    }

    public MergedDraft conflicts(List<DraftConflict> value) {
        put("conflicts", value);
        return this;
    }

    public Boolean merged() {
        return read("merged", Boolean.class);
    }

    public MergedDraft merged(Boolean value) {
        put("merged", value);
        return this;
    }

    /** What's kept of how things are after it. */
    public VersionInfo version() {
        return read("version", VersionInfo.class);
    }

    public MergedDraft version(VersionInfo value) {
        put("version", value);
        return this;
    }
}
