import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.Base64;
import org.apache.jena.rdf.model.*;
import org.apache.jena.riot.*;
import org.apache.jena.riot.system.ErrorHandlerFactory;

// Test-only adapter; not part of the Rust dependency graph.
class RdfReference {
    static String decode(String s) { return new String(Base64.getDecoder().decode(s), StandardCharsets.UTF_8); }
    static String encode(String s) { return Base64.getEncoder().encodeToString(s.getBytes(StandardCharsets.UTF_8)); }
    static Model parse(String text, Lang lang, String base) {
        Model model = ModelFactory.createDefaultModel();
        RDFParser.fromString(text, lang).base(base).errorHandler(ErrorHandlerFactory.errorHandlerNoLogging).parse(model);
        return model;
    }
    static String write(Model model, Lang lang) {
        ByteArrayOutputStream output = new ByteArrayOutputStream();
        if (lang.equals(Lang.RDFXML)) {
            // Preserve explicit XMLLiteral lexical values in reference exports.
            RDFWriter.create().source(model).format(RDFFormat.RDFXML_PLAIN)
                .set(SysRIOT.sysRdfWriterProperties, java.util.Map.of("blockRules", "parseTypeLiteralPropertyElt"))
                .output(output);
        } else { RDFDataMgr.write(output, model, lang); }
        return output.toString(StandardCharsets.UTF_8);
    }
    public static void main(String[] args) throws Exception {
        BufferedReader reader = new BufferedReader(new InputStreamReader(System.in, StandardCharsets.UTF_8));
        for (String line; (line = reader.readLine()) != null;) {
            try {
                String[] fields = line.split("\t", -1);
                if (fields[0].equals("parse")) {
                    Model model = parse(decode(fields[1]), Lang.RDFXML, decode(fields[2]));
                    System.out.println("RDF_REF\tOK\t" + encode(write(model, Lang.NTRIPLES)) + "\t" + encode(write(model, Lang.RDFXML)));
                } else if (fields[0].equals("iso")) {
                    Model a = parse(decode(fields[1]), Lang.NTRIPLES, "urn:test:base");
                    Model b = parse(decode(fields[2]), Lang.NTRIPLES, "urn:test:base");
                    System.out.println("RDF_REF\tOK\t" + a.isIsomorphicWith(b));
                } else { throw new IllegalArgumentException("unknown command"); }
            } catch (Exception error) { System.out.println("RDF_REF\tERR\t" + encode(error.toString())); }
        }
    }
}
