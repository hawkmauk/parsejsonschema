pub fn add_rules(tokens: &mut Vec<String>) {
        // Identification Rules
        tokens.push("Identification = ( \"<\" declaredShortName: NAME \">\" )? ( declaredName: NAME )?".to_string());

        // Relationship Rules
        tokens.push("RelationshipBody = \";\" | \"{\" RelationshipOwnedElement* \"}\"".to_string());
        tokens.push("RelationshipOwnedElement = ownedRelatedElement += OwnedRelatedElement | ownedRelationship += OwnedAnnotation".to_string());
        tokens.push("OwnedRelatedElement = NonFeatureElement | FeatureElement".to_string());
    
        // Dependency
        tokens.push("Dependency = ( ownedRelationship += PrefixMetadataAnnotation )* \"dependency\" ( Identification? \"from\" )? client += QualifiedName ( \",\" client += QualifiedName )* \"to\" supplier += QualifiedName ( \",\" supplier += QualifiedName )* RelationshipBody".to_string());
    
        // Annotations
        tokens.push("Annotation = annotatedElement = QualifiedName".to_string());
        tokens.push("OwnedAnnotation = annotatingElement = AnnotatingElement { ownedRelatedElement += annotatingElement }".to_string());
    
        // Comment & Documentation
        tokens.push("Comment = ( \"comment\" Identification ( \"about\" annotation += Annotation { ownedRelationship += annotation } ( \",\" annotation += Annotation { ownedRelationship += annotation } )* )? )? ( \"locale\" locale = STRING_VALUE )? body = REGULAR_COMMENT".to_string());
        tokens.push("Documentation = \"doc\" Identification ( \"locale\" locale = STRING_VALUE )? body = REGULAR_COMMENT".to_string());
    
        // Namespace Rules
        tokens.push("RootNamespace = NamespaceBodyElement*".to_string());
        tokens.push("Namespace = ( ownedRelationship += PrefixMetadataMember )* NamespaceDeclaration NamespaceBody".to_string());
        tokens.push("NamespaceDeclaration = \"namespace\" Identification".to_string());
        tokens.push("NamespaceBody = \";\" | \"{\" NamespaceBodyElement* \"}\"".to_string());
        tokens.push("NamespaceBodyElement = ownedRelationship += NamespaceMember | ownedRelationship += AliasMember | ownedRelationship += Import".to_string());
    
        // Membership & Visibility
        tokens.push("MemberPrefix = ( visibility = VisibilityIndicator )?".to_string());
        tokens.push("VisibilityIndicator = \"public\" | \"private\" | \"protected\"".to_string());
    
        // Namespace Member Rules
        tokens.push("NamespaceMember = NonFeatureMember | NamespaceFeatureMember".to_string());
        tokens.push("NonFeatureMember = MemberPrefix ownedRelatedElement += MemberElement".to_string());
        tokens.push("NamespaceFeatureMember = MemberPrefix ownedRelatedElement += FeatureElement".to_string());
    
        // Alias Member
        tokens.push("AliasMember = MemberPrefix \"alias\" ( \"<\" memberShortName = NAME \">\" )? ( memberName = NAME )? \"for\" memberElement = QualifiedName RelationshipBody".to_string());
    
        // Qualified Name
        tokens.push("QualifiedName = ( NAME \"::\" )* NAME".to_string());
    
        // Import Rules
        tokens.push("Import = ( visibility = VisibilityIndicator )? \"import\" ( isImportAll ?= \"all\" )? ImportDeclaration RelationshipBody".to_string());
        tokens.push("ImportDeclaration = MembershipImport | NamespaceImport".to_string());
        tokens.push("MembershipImport = importedMembership = QualifiedName ( \"::\" isRecursive ?= \"**\" )?".to_string());
        tokens.push("NamespaceImport = importedNamespace = QualifiedName \"::\" \"*\" ( \"::\" isRecursive ?= \"**\" )? | importedNamespace = FilterPackage { ownedRelatedElement += importedNamespace }".to_string());
    
        // Filter Package
        tokens.push("FilterPackage = ownedRelationship += ImportDeclaration ( ownedRelationship += FilterPackageMember )+".to_string());
        tokens.push("FilterPackageMember = \"[\" ownedRelatedElement += OwnedExpression \"]\" { visibility = \"private\" }".to_string());
    
        // Member Elements
        tokens.push("MemberElement = AnnotatingElement | NonFeatureElement".to_string());
        tokens.push("NonFeatureElement = Dependency | Namespace | Type | Classifier | DataType | Class | Structure | Metaclass | Association | AssociationStructure | Interaction | Behavior | Function | Predicate | Multiplicity | Package | LibraryPackage | Specialization | Conjugation | Subclassification | Disjoining | FeatureInverting | FeatureTyping | Subsetting | Redefinition | TypeFeaturing".to_string());
    
        // Feature Elements
        tokens.push("FeatureElement = Feature | Step | Expression | BooleanExpression | Invariant | Connector | BindingConnector | Succession | ItemFlow | SuccessionItemFlow".to_string());
    
}
