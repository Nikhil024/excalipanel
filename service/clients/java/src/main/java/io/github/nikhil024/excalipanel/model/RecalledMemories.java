// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** The ones that come closest, the closest first. */
public final class RecalledMemories extends Thing {
    public List<LandscapeMemory> memories() {
        return readList("memories", LandscapeMemory.class);
    }

    public RecalledMemories memories(List<LandscapeMemory> value) {
        put("memories", value);
        return this;
    }
}
